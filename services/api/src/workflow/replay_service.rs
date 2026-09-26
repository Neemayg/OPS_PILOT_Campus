use crate::db::DbPool;
use crate::domain::incident::Incident;
use crate::domain::memory::{
    DurationSummary, IncidentReplayResponse, ReplayEvent, TraceabilityGraph,
};
use crate::domain::outcome::OutcomeRow;
use crate::domain::task::TaskRow;
use crate::errors::AppError;
use chrono::{DateTime, Utc};
use serde_json::Value;

pub struct AuditReplayService;

impl AuditReplayService {
    pub async fn get_incident_replay(
        pool: &DbPool,
        incident_id: &str,
    ) -> Result<IncidentReplayResponse, AppError> {
        // 1. Fetch incident
        let incident = sqlx::query_as::<_, Incident>(
            "SELECT id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at FROM incidents WHERE id = ?",
        )
        .bind(incident_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("INCIDENT_NOT_FOUND: Incident {} not found", incident_id)))?;

        // 2. Fetch linked traceability object IDs
        let und_id: Option<String> = sqlx::query_scalar(
            "SELECT id FROM incident_understandings WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
        )
        .bind(incident_id)
        .fetch_optional(pool)
        .await?;

        let ctx_id: Option<String> = sqlx::query_scalar(
            "SELECT id FROM incident_contexts WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
        )
        .bind(incident_id)
        .fetch_optional(pool)
        .await?;

        let dec_id: Option<String> = sqlx::query_scalar(
            "SELECT id FROM incident_decisions WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
        )
        .bind(incident_id)
        .fetch_optional(pool)
        .await?;

        let pol_id: Option<String> = sqlx::query_scalar(
            "SELECT id FROM incident_policy_evaluations WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
        )
        .bind(incident_id)
        .fetch_optional(pool)
        .await?;

        let task_ids: Vec<String> =
            sqlx::query_scalar("SELECT id FROM tasks WHERE incident_id = ?")
                .bind(incident_id)
                .fetch_all(pool)
                .await?;

        let evidence_ids: Vec<String> =
            sqlx::query_scalar("SELECT id FROM evidence WHERE incident_id = ?")
                .bind(incident_id)
                .fetch_all(pool)
                .await?;

        let verification_ids: Vec<String> =
            sqlx::query_scalar("SELECT id FROM verifications WHERE incident_id = ?")
                .bind(incident_id)
                .fetch_all(pool)
                .await?;

        let _outcome_id: Option<String> =
            sqlx::query_scalar("SELECT id FROM outcomes WHERE incident_id = ? LIMIT 1")
                .bind(incident_id)
                .fetch_optional(pool)
                .await?;

        // 3. Query audit events (Read-only, chronological, complete - INVARIANT 23 & 24)
        let search_pattern = format!("%{}%", incident_id);
        let audit_rows: Vec<(String, String, String, String, String, String, String)> =
            sqlx::query_as(
                r#"
            SELECT id, event_type, resource_type, resource_id, actor_id, timestamp, details
            FROM audit_events
            WHERE resource_id = ? OR details LIKE ?
            ORDER BY timestamp ASC
            "#,
            )
            .bind(incident_id)
            .bind(&search_pattern)
            .fetch_all(pool)
            .await?;

        let mut events: Vec<ReplayEvent> = Vec::new();
        for (id, event_type, resource_type, resource_id, actor_id, timestamp, details_str) in
            audit_rows
        {
            let details: Value = serde_json::from_str(&details_str).unwrap_or(Value::Null);
            events.push(ReplayEvent {
                id,
                timestamp,
                event_type,
                actor_id,
                resource_type,
                resource_id,
                details,
            });
        }

        // Deduplicate audit events by ID in case query matches both resource_id and details
        events.dedup_by(|a, b| a.id == b.id);

        // 4. Duration summary calculation
        let first_task = sqlx::query_as::<_, TaskRow>(
            "SELECT * FROM tasks WHERE incident_id = ? ORDER BY created_at ASC LIMIT 1",
        )
        .bind(incident_id)
        .fetch_optional(pool)
        .await?;

        let outcome =
            sqlx::query_as::<_, OutcomeRow>("SELECT * FROM outcomes WHERE incident_id = ? LIMIT 1")
                .bind(incident_id)
                .fetch_optional(pool)
                .await?;

        let inc_created_dt = DateTime::parse_from_rfc3339(&incident.created_at).ok();

        let time_to_task_creation_seconds = match (&inc_created_dt, &first_task) {
            (Some(c_dt), Some(t)) => {
                if let Ok(t_dt) = DateTime::parse_from_rfc3339(&t.created_at) {
                    Some((t_dt.with_timezone(&Utc) - c_dt.with_timezone(&Utc)).num_seconds())
                } else {
                    None
                }
            }
            _ => None,
        };

        let time_to_task_completion_seconds = match &first_task {
            Some(t) => {
                if let (Ok(st), Some(comp_str)) =
                    (DateTime::parse_from_rfc3339(&t.created_at), &t.completed_at)
                {
                    if let Ok(ct) = DateTime::parse_from_rfc3339(comp_str) {
                        Some((ct.with_timezone(&Utc) - st.with_timezone(&Utc)).num_seconds())
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            None => None,
        };

        let time_to_verification_seconds = match (&first_task, &outcome) {
            (Some(t), Some(o)) => {
                if let (Some(comp_str), Ok(o_dt)) = (
                    &t.completed_at,
                    DateTime::parse_from_rfc3339(&o.resolved_at),
                ) {
                    if let Ok(ct) = DateTime::parse_from_rfc3339(comp_str) {
                        Some((o_dt.with_timezone(&Utc) - ct.with_timezone(&Utc)).num_seconds())
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            _ => None,
        };

        let total_resolution_duration_seconds =
            outcome.as_ref().and_then(|o| o.resolution_duration_seconds);

        let duration_summary = DurationSummary {
            total_resolution_duration_seconds,
            time_to_task_creation_seconds,
            time_to_task_completion_seconds,
            time_to_verification_seconds,
        };

        let traceability = TraceabilityGraph {
            incident_id: incident_id.to_string(),
            understanding_id: und_id,
            context_id: ctx_id,
            decision_id: dec_id,
            policy_evaluation_id: pol_id,
            task_ids,
            evidence_ids,
            verification_ids,
            outcome_id: outcome.map(|o| o.id),
        };

        Ok(IncidentReplayResponse {
            incident_id: incident_id.to_string(),
            timeline_version: "1.0".to_string(),
            current_state: incident.status,
            events,
            duration_summary,
            traceability,
        })
    }
}
