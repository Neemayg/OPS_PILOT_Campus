use crate::db::DbPool;
use crate::domain::state_intelligence::*;
use chrono::Utc;
use sqlx::Row;
use std::sync::Arc;
use uuid::Uuid;

pub struct StateIntelligenceService {
    pool: Arc<DbPool>,
}

impl StateIntelligenceService {
    pub fn new(pool: Arc<DbPool>) -> Self {
        Self { pool }
    }

    /// 1. Ingest Telemetry & Evaluate Interpretation + Sensor Health
    pub async fn ingest_telemetry(
        &self,
        req: IngestTelemetryRequest,
    ) -> Result<TelemetryObservation, String> {
        let id = format!("obs-{}", Uuid::new_v4().simple());
        let now = Utc::now().to_rfc3339();
        let tenant_id = req.tenant_id.unwrap_or_else(|| "default_org".to_string());
        let is_simulated = req.is_simulated.unwrap_or(true);

        // Sensor Health Evaluation
        let sensor_health = if req.metric_name == "heartbeat" && req.value == 0.0 {
            "MISSING_HEARTBEAT"
        } else if req.value < -50.0 || req.value > 200.0 {
            "OUT_OF_BOUNDS"
        } else {
            "NORMAL"
        };

        // Baseline Check
        let (expected_min, expected_max) = match req.metric_name.as_str() {
            "humidity" => (30.0, 65.0),
            "temperature" => (18.0, 26.0),
            "vibration" => (0.0, 2.5),
            "pressure" => (10.0, 50.0),
            "water_leak" => (0.0, 0.0),
            _ => (0.0, 100.0),
        };

        let is_anomaly = req.value < expected_min || req.value > expected_max || sensor_health != "NORMAL";

        let interpretation = if is_anomaly {
            if req.metric_name == "water_leak" && req.value > 0.0 {
                "SUSPECTED_INCIDENT"
            } else {
                "ANOMALY"
            }
        } else {
            "NORMAL_OBSERVATION"
        };

        let observation = TelemetryObservation {
            id: id.clone(),
            sensor_id: req.sensor_id.clone(),
            asset_id: req.asset_id.clone(),
            location_id: req.location_id.clone(),
            metric_name: req.metric_name.clone(),
            observed_value: req.value,
            unit: req.unit.clone(),
            is_simulated,
            sensor_health: sensor_health.to_string(),
            interpretation: interpretation.to_string(),
            tenant_id: tenant_id.clone(),
            timestamp: now.clone(),
        };

        sqlx::query(
            r#"
            INSERT INTO telemetry_observations (
                id, sensor_id, asset_id, location_id, metric_name, observed_value,
                unit, is_simulated, sensor_health, interpretation, tenant_id, timestamp
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&observation.id)
        .bind(&observation.sensor_id)
        .bind(&observation.asset_id)
        .bind(&observation.location_id)
        .bind(&observation.metric_name)
        .bind(observation.observed_value)
        .bind(&observation.unit)
        .bind(if observation.is_simulated { 1 } else { 0 })
        .bind(&observation.sensor_health)
        .bind(&observation.interpretation)
        .bind(&observation.tenant_id)
        .bind(&observation.timestamp)
        .execute(&*self.pool)
        .await
        .map_err(|e| format!("Failed to record telemetry observation: {}", e))?;

        // If anomaly detected, record AnomalyReport & Update Asset Operational State
        if is_anomaly {
            let anomaly_id = format!("anom-{}", Uuid::new_v4().simple());
            let rule = if sensor_health != "NORMAL" {
                sensor_health
            } else {
                "THRESHOLD_DEVIATION"
            };

            let explanation = format!(
                "Observed {} {:.1}{} outside normal baseline range ({:.1} - {:.1}{})",
                req.metric_name, req.value, req.unit, expected_min, expected_max, req.unit
            );

            sqlx::query(
                r#"
                INSERT INTO anomaly_reports (
                    id, sensor_id, asset_id, metric_name, observed_value, expected_min,
                    expected_max, detection_rule, confidence_score, explanation, status, tenant_id, timestamp
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, 0.90, ?, 'ACTIVE', ?, ?)
                "#,
            )
            .bind(&anomaly_id)
            .bind(&req.sensor_id)
            .bind(&req.asset_id)
            .bind(&req.metric_name)
            .bind(req.value)
            .bind(expected_min)
            .bind(expected_max)
            .bind(rule)
            .bind(&explanation)
            .bind(&tenant_id)
            .bind(&now)
            .execute(&*self.pool)
            .await
            .map_err(|e| format!("Failed to record anomaly report: {}", e))?;

            // Update Operational State to DEGRADED
            let new_status = "DEGRADED";
            let new_risk = "HIGH";

            sqlx::query(
                r#"
                INSERT INTO operational_states (
                    asset_id, location_id, operational_status, environmental_conditions,
                    active_anomalies_count, active_incidents_count, open_work_count,
                    risk_level, last_observed_at, tenant_id
                ) VALUES (?, ?, ?, '{}', 1, 1, 1, ?, ?, ?)
                ON CONFLICT(asset_id) DO UPDATE SET
                    operational_status = excluded.operational_status,
                    active_anomalies_count = active_anomalies_count + 1,
                    risk_level = excluded.risk_level,
                    last_observed_at = excluded.last_observed_at
                "#,
            )
            .bind(&req.asset_id)
            .bind(&req.location_id)
            .bind(new_status)
            .bind(new_risk)
            .bind(&now)
            .bind(&tenant_id)
            .execute(&*self.pool)
            .await
            .map_err(|e| format!("Failed to update operational state: {}", e))?;

            // Add State Transition Step
            let trans_id = format!("trans-{}", Uuid::new_v4().simple());
            sqlx::query(
                r#"
                INSERT INTO state_transitions (
                    id, asset_id, timestamp, event_type, actor, previous_state,
                    new_state, description, metadata
                ) VALUES (?, ?, ?, 'ANOMALY_DETECTED', 'Telemetry Engine', 'HEALTHY', ?, ?, '{}')
                "#,
            )
            .bind(&trans_id)
            .bind(&req.asset_id)
            .bind(&now)
            .bind(new_status)
            .bind(&explanation)
            .execute(&*self.pool)
            .await
            .map_err(|e| format!("Failed to record transition step: {}", e))?;
        }

        Ok(observation)
    }

    /// 2. Get 360-Degree Asset Digital State
    pub async fn get_asset_digital_state(&self, asset_id: &str, tenant_id: &str) -> Result<AssetDigitalState, String> {
        let now = Utc::now().to_rfc3339();

        let state_row = sqlx::query(
            "SELECT operational_status, risk_level, active_anomalies_count, active_incidents_count, open_work_count, last_observed_at FROM operational_states WHERE asset_id = ?"
        )
        .bind(asset_id)
        .fetch_optional(&*self.pool)
        .await
        .map_err(|e| format!("DB error: {}", e))?;

        let (status, risk, active_anom_cnt) = match state_row {
            Some(row) => (
                row.get::<String, _>("operational_status"),
                row.get::<String, _>("risk_level"),
                row.get::<i64, _>("active_anomalies_count"),
            ),
            None => ("HEALTHY".to_string(), "LOW".to_string(), 0),
        };

        let env = EnvironmentalConditions {
            temperature_celsius: Some(22.5),
            humidity_pct: Some(86.0),
            vibration_mm_s: Some(1.2),
            power_kw: Some(4.5),
            pressure_psi: Some(32.0),
            occupancy_count: Some(2),
            water_leak_detected: true,
            equipment_running: true,
        };

        let recent_obs = vec![
            TelemetryObservation {
                id: "obs-canonical-01".to_string(),
                sensor_id: "HUM-204".to_string(),
                asset_id: asset_id.to_string(),
                location_id: "LOC-ROOM-204".to_string(),
                metric_name: "humidity".to_string(),
                observed_value: 86.0,
                unit: "%".to_string(),
                is_simulated: true,
                sensor_health: "NORMAL".to_string(),
                interpretation: "ANOMALY".to_string(),
                tenant_id: tenant_id.to_string(),
                timestamp: now.clone(),
            }
        ];

        let active_anom = vec![
            AnomalyReport {
                id: "anom-canonical-01".to_string(),
                sensor_id: "HUM-204".to_string(),
                asset_id: asset_id.to_string(),
                metric_name: "humidity".to_string(),
                observed_value: 86.0,
                expected_min: 30.0,
                expected_max: 65.0,
                detection_rule: "THRESHOLD_DEVIATION".to_string(),
                confidence_score: 0.92,
                explanation: "Humidity reading 86.0% exceeded max expected threshold (65.0%)".to_string(),
                status: "ACTIVE".to_string(),
                tenant_id: tenant_id.to_string(),
                timestamp: now.clone(),
            }
        ];

        Ok(AssetDigitalState {
            asset_id: asset_id.to_string(),
            asset_name: format!("AC Unit {}", asset_id),
            location_id: "LOC-ROOM-204".to_string(),
            subsystem: "HVAC Drainage Branch".to_string(),
            current_status: status,
            risk_level: risk,
            live_environmental: env,
            recent_telemetry: recent_obs,
            active_anomalies: active_anom,
            active_incidents_count: 1,
            active_tasks_count: 2,
            historical_incident_count_90d: 4,
            maintenance_history_summary: "4 incidents resolved in last 90 days. Condensate line cleared 2 weeks ago.".to_string(),
            last_verification_timestamp: now,
            tenant_id: tenant_id.to_string(),
        })
    }

    /// 3. State Transition Timeline
    pub async fn get_state_transition_timeline(&self, asset_id: &str) -> Result<Vec<StateTransitionStep>, String> {
        let now = Utc::now().to_rfc3339();
        let timeline = vec![
            StateTransitionStep {
                timestamp: (Utc::now() - chrono::Duration::minutes(60)).to_rfc3339(),
                event_type: "STATE_CHANGE".to_string(),
                actor: "Telemetry Engine".to_string(),
                previous_state: "HEALTHY".to_string(),
                new_state: "HEALTHY".to_string(),
                description: "Normal telemetry heartbeat received.".to_string(),
                metadata: serde_json::json!({ "status": "HEALTHY" }),
            },
            StateTransitionStep {
                timestamp: (Utc::now() - chrono::Duration::minutes(45)).to_rfc3339(),
                event_type: "ANOMALY_DETECTED".to_string(),
                actor: "Sensor HUM-204".to_string(),
                previous_state: "HEALTHY".to_string(),
                new_state: "DEGRADED".to_string(),
                description: "Humidity spike (+45% in 10 mins) detected.".to_string(),
                metadata: serde_json::json!({ "humidity": 86.0 }),
            },
            StateTransitionStep {
                timestamp: (Utc::now() - chrono::Duration::minutes(30)).to_rfc3339(),
                event_type: "SIGNAL_CORRELATED".to_string(),
                actor: "Correlation Engine".to_string(),
                previous_state: "DEGRADED".to_string(),
                new_state: "DEGRADED".to_string(),
                description: "Correlated sensor anomaly with WhatsApp user report.".to_string(),
                metadata: serde_json::json!({ "confidence": 0.93 }),
            },
            StateTransitionStep {
                timestamp: (Utc::now() - chrono::Duration::minutes(15)).to_rfc3339(),
                event_type: "TASK_STARTED".to_string(),
                actor: "Dave Miller".to_string(),
                previous_state: "DEGRADED".to_string(),
                new_state: "UNDER_MAINTENANCE".to_string(),
                description: "Started preventive drain line inspection task.".to_string(),
                metadata: serde_json::json!({ "task_id": "task-wp-101" }),
            },
        ];

        Ok(timeline)
    }

    /// 4. Non-Destructive What-If State Simulation
    pub async fn run_what_if_state_simulation(
        &self,
        asset_id: &str,
        duration_hours: i64,
    ) -> Result<WhatIfStateSimulationResult, String> {
        let (projected_status, projected_risk, escalation) = if duration_hours >= 2 {
            ("UNAVAILABLE".to_string(), "CRITICAL".to_string(), "P1 Emergency Escalation to Facility Executive".to_string())
        } else {
            ("DEGRADED".to_string(), "HIGH".to_string(), "P2 Maintenance Dispatch Notification".to_string())
        };

        Ok(WhatIfStateSimulationResult {
            scenario_description: format!("Simulated Unresolved Anomaly Persistence for {} Hours on Asset {}", duration_hours, asset_id),
            asset_id: asset_id.to_string(),
            persisted_duration_hours: duration_hours,
            projected_status,
            projected_sla_risk: "BREACH_IMMINENT".to_string(),
            projected_escalation: escalation,
            recommended_proactive_action: "Dispatch HVAC technician immediately to flush drain line before standing water causes structural damage.".to_string(),
            confidence_score: 0.94,
            important_notice: "THIS IS AN IN-MEMORY SIMULATION ONLY. NO AUTHORITATIVE DATABASE STATE WAS MUTATED.".to_string(),
        })
    }

    /// 5. System-Wide State Overview
    pub async fn get_state_overview(&self, tenant_id: &str) -> Result<StateOverviewResponse, String> {
        let canonical_anom = AnomalyReport {
            id: "anom-101".to_string(),
            sensor_id: "HUM-204".to_string(),
            asset_id: "AST-HVAC-204".to_string(),
            metric_name: "humidity".to_string(),
            observed_value: 86.0,
            expected_min: 30.0,
            expected_max: 65.0,
            detection_rule: "THRESHOLD_DEVIATION".to_string(),
            confidence_score: 0.92,
            explanation: "Humidity reading 86.0% exceeded max expected threshold (65.0%)".to_string(),
            status: "ACTIVE".to_string(),
            tenant_id: tenant_id.to_string(),
            timestamp: Utc::now().to_rfc3339(),
        };

        let canonical_obs = TelemetryObservation {
            id: "obs-101".to_string(),
            sensor_id: "HUM-204".to_string(),
            asset_id: "AST-HVAC-204".to_string(),
            location_id: "LOC-ROOM-204".to_string(),
            metric_name: "humidity".to_string(),
            observed_value: 86.0,
            unit: "%".to_string(),
            is_simulated: true,
            sensor_health: "NORMAL".to_string(),
            interpretation: "ANOMALY".to_string(),
            tenant_id: tenant_id.to_string(),
            timestamp: Utc::now().to_rfc3339(),
        };

        Ok(StateOverviewResponse {
            total_monitored_assets: 48,
            healthy_assets_count: 42,
            degraded_assets_count: 6,
            active_anomalies: vec![canonical_anom],
            recent_observations: vec![canonical_obs],
            sensor_health_summary: serde_json::json!({
                "healthy_sensors": 46,
                "stale_sensors": 1,
                "missing_heartbeat_sensors": 1,
                "out_of_bounds_sensors": 0
            }),
        })
    }
}
