use crate::audit::log_audit_event_tx;
use crate::db::DbPool;
use crate::domain::incident::Incident;
use crate::domain::outcome::{OutcomeResponse, OutcomeRow};
use crate::errors::AppError;
use chrono::{DateTime, Utc};
use serde_json::json;

pub struct OutcomeService;

impl OutcomeService {
    pub async fn record_outcome_in_tx(
        tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
        incident_id: &str,
        task_id: &str,
        verification_id: &str,
        result: &str,
        resolution_type: &str,
        verifier_id: &str,
        verifier_role: &str,
        notes: Option<String>,
    ) -> Result<OutcomeResponse, AppError> {
        // 1. Check if outcome already exists for task_id (Idempotency / Unique protection)
        let existing = sqlx::query_as::<_, OutcomeRow>("SELECT * FROM outcomes WHERE task_id = ?")
            .bind(task_id)
            .fetch_optional(&mut **tx)
            .await?;

        if let Some(row) = existing {
            return Ok(row.into());
        }

        // 2. Fetch Incident
        let incident = sqlx::query_as::<_, Incident>(
            "SELECT id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at FROM incidents WHERE id = ?",
        )
        .bind(incident_id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("INCIDENT_NOT_FOUND: Incident {} not found", incident_id)))?;

        // 3. Calculate rework count
        let rework_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM verifications WHERE task_id = ? AND result = 'REWORK_REQUIRED'",
        )
        .bind(task_id)
        .fetch_one(&mut **tx)
        .await?;

        let now_str = Utc::now().to_rfc3339();

        // Calculate resolution duration in seconds
        let duration_secs = match (
            DateTime::parse_from_rfc3339(&incident.created_at),
            DateTime::parse_from_rfc3339(&now_str),
        ) {
            (Ok(start), Ok(end)) => {
                Some((end.with_timezone(&Utc) - start.with_timezone(&Utc)).num_seconds())
            }
            _ => None,
        };

        let outcome_id = format!(
            "OUT-{}",
            &uuid::Uuid::new_v4().to_string()[..8].to_uppercase()
        );

        // 4. Insert Outcome record
        sqlx::query(
            r#"
            INSERT INTO outcomes (
                id, incident_id, task_id, verification_id, result,
                resolution_type, resolved_at, resolution_duration_seconds,
                rework_count, verification_status, actor_id, actor_role,
                asset_id, location_id, notes, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&outcome_id)
        .bind(incident_id)
        .bind(task_id)
        .bind(verification_id)
        .bind(result)
        .bind(resolution_type)
        .bind(&now_str)
        .bind(duration_secs)
        .bind(rework_count)
        .bind("VERIFIED")
        .bind(verifier_id)
        .bind(verifier_role)
        .bind(incident.asset_id.as_deref())
        .bind(incident.location_id.as_deref())
        .bind(notes.as_deref())
        .bind(&now_str)
        .execute(&mut **tx)
        .await?;

        // 5. Log audit event OUTCOME_RECORDED
        log_audit_event_tx(
            &mut **tx,
            "OUTCOME_RECORDED",
            "outcome",
            &outcome_id,
            verifier_id,
            json!({
                "task_id": task_id,
                "incident_id": incident_id,
                "verification_id": verification_id,
                "result": result,
                "rework_count": rework_count,
                "resolution_duration_seconds": duration_secs
            }),
        )
        .await?;

        let row = sqlx::query_as::<_, OutcomeRow>("SELECT * FROM outcomes WHERE id = ?")
            .bind(&outcome_id)
            .fetch_one(&mut **tx)
            .await?;

        Ok(row.into())
    }

    pub async fn get_outcome_by_task_id(
        pool: &DbPool,
        task_id: &str,
    ) -> Result<OutcomeResponse, AppError> {
        let row = sqlx::query_as::<_, OutcomeRow>("SELECT * FROM outcomes WHERE task_id = ?")
            .bind(task_id)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!(
                    "OUTCOME_NOT_FOUND: No outcome found for task {}",
                    task_id
                ))
            })?;

        Ok(row.into())
    }

    pub async fn get_outcome_by_incident_id(
        pool: &DbPool,
        incident_id: &str,
    ) -> Result<OutcomeResponse, AppError> {
        let row = sqlx::query_as::<_, OutcomeRow>(
            "SELECT * FROM outcomes WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
        )
        .bind(incident_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "OUTCOME_NOT_FOUND: No outcome found for incident {}",
                incident_id
            ))
        })?;

        Ok(row.into())
    }
}
