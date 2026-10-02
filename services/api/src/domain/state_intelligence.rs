use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum OperationalStatus {
    Healthy,
    Monitored,
    Degraded,
    UnderMaintenance,
    Unavailable,
}

impl ToString for OperationalStatus {
    fn to_string(&self) -> String {
        match self {
            OperationalStatus::Healthy => "HEALTHY".to_string(),
            OperationalStatus::Monitored => "MONITORED".to_string(),
            OperationalStatus::Degraded => "DEGRADED".to_string(),
            OperationalStatus::UnderMaintenance => "UNDER_MAINTENANCE".to_string(),
            OperationalStatus::Unavailable => "UNAVAILABLE".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ObservationInterpretation {
    NormalObservation,
    Anomaly,
    SuspectedIncident,
    ConfirmedIncident,
}

impl ToString for ObservationInterpretation {
    fn to_string(&self) -> String {
        match self {
            ObservationInterpretation::NormalObservation => "NORMAL_OBSERVATION".to_string(),
            ObservationInterpretation::Anomaly => "ANOMALY".to_string(),
            ObservationInterpretation::SuspectedIncident => "SUSPECTED_INCIDENT".to_string(),
            ObservationInterpretation::ConfirmedIncident => "CONFIRMED_INCIDENT".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentalConditions {
    pub temperature_celsius: Option<f64>,
    pub humidity_pct: Option<f64>,
    pub vibration_mm_s: Option<f64>,
    pub power_kw: Option<f64>,
    pub pressure_psi: Option<f64>,
    pub occupancy_count: Option<i64>,
    pub water_leak_detected: bool,
    pub equipment_running: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryObservation {
    pub id: String,
    pub sensor_id: String,
    pub asset_id: String,
    pub location_id: String,
    pub metric_name: String, // temperature, humidity, vibration, power, pressure, water_leak
    pub observed_value: f64,
    pub unit: String,
    pub is_simulated: bool,
    pub sensor_health: String, // NORMAL, STALE_READING, MISSING_HEARTBEAT, OUT_OF_BOUNDS, DISCONNECTED
    pub interpretation: String, // NORMAL_OBSERVATION, ANOMALY, SUSPECTED_INCIDENT, CONFIRMED_INCIDENT
    pub tenant_id: String,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalyReport {
    pub id: String,
    pub sensor_id: String,
    pub asset_id: String,
    pub metric_name: String,
    pub observed_value: f64,
    pub expected_min: f64,
    pub expected_max: f64,
    pub detection_rule: String, // THRESHOLD_DEVIATION, RATE_OF_CHANGE, SUSTAINED_ABNORMAL, MISSING_HEARTBEAT
    pub confidence_score: f64,
    pub explanation: String,
    pub status: String, // ACTIVE, CONFIRMED_INCIDENT, FALSE_POSITIVE, RESOLVED
    pub tenant_id: String,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationalBaseline {
    pub asset_id: String,
    pub metric_name: String,
    pub expected_min: f64,
    pub expected_max: f64,
    pub mean_value: f64,
    pub std_deviation: f64,
    pub sample_count: i64,
    pub window_days: i64,
    pub freshness_timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationalState {
    pub asset_id: String,
    pub location_id: String,
    pub operational_status: String, // HEALTHY, MONITORED, DEGRADED, UNDER_MAINTENANCE, UNAVAILABLE
    pub environmental_conditions: EnvironmentalConditions,
    pub active_anomalies_count: i64,
    pub active_incidents_count: i64,
    pub open_work_count: i64,
    pub risk_level: String, // LOW, MEDIUM, HIGH, CRITICAL
    pub last_observed_at: String,
    pub tenant_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetDigitalState {
    pub asset_id: String,
    pub asset_name: String,
    pub location_id: String,
    pub subsystem: String,
    pub current_status: String,
    pub risk_level: String,
    pub live_environmental: EnvironmentalConditions,
    pub recent_telemetry: Vec<TelemetryObservation>,
    pub active_anomalies: Vec<AnomalyReport>,
    pub active_incidents_count: i64,
    pub active_tasks_count: i64,
    pub historical_incident_count_90d: i64,
    pub maintenance_history_summary: String,
    pub last_verification_timestamp: String,
    pub tenant_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateTransitionStep {
    pub timestamp: String,
    pub event_type: String, // STATE_CHANGE, ANOMALY_DETECTED, SIGNAL_CORRELATED, INCIDENT_CONFIRMED, PLAN_APPROVED, TASK_STARTED, TASK_COMPLETED, VERIFICATION_PASSED
    pub actor: String,
    pub previous_state: String,
    pub new_state: String,
    pub description: String,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhatIfStateSimulationResult {
    pub scenario_description: String,
    pub asset_id: String,
    pub persisted_duration_hours: i64,
    pub projected_status: String,
    pub projected_sla_risk: String,
    pub projected_escalation: String,
    pub recommended_proactive_action: String,
    pub confidence_score: f64,
    pub important_notice: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestTelemetryRequest {
    pub sensor_id: String,
    pub asset_id: String,
    pub location_id: String,
    pub metric_name: String,
    pub value: f64,
    pub unit: String,
    pub is_simulated: Option<bool>,
    pub tenant_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunWhatIfSimulationRequest {
    pub asset_id: String,
    pub anomaly_duration_hours: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateOverviewResponse {
    pub total_monitored_assets: i64,
    pub healthy_assets_count: i64,
    pub degraded_assets_count: i64,
    pub active_anomalies: Vec<AnomalyReport>,
    pub recent_observations: Vec<TelemetryObservation>,
    pub sensor_health_summary: serde_json::Value,
}
