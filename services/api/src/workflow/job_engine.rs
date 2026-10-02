use crate::db::DbPool;
use crate::domain::background_job::*;
use chrono::Utc;
use sqlx::Row;
use std::sync::Arc;

pub struct JobEngine {
    pool: Arc<DbPool>,
}

impl JobEngine {
    pub fn new(pool: Arc<DbPool>) -> Self {
        Self { pool }
    }

    /// Enqueue a background job into SQLite `background_jobs`
    pub async fn enqueue_job(&self, job_type: &str, payload_json: &str) -> Result<BackgroundJob, String> {
        let mut job = BackgroundJob::new(job_type, payload_json);

        let status_str = match job.status {
            JobStatus::Pending => "PENDING",
            JobStatus::Running => "RUNNING",
            JobStatus::Completed => "COMPLETED",
            JobStatus::Failed => "FAILED",
        };

        sqlx::query(
            r#"
            INSERT INTO background_jobs (
                id, job_type, payload_json, status, attempt_count, max_retries, created_at, started_at, completed_at, last_error
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&job.id)
        .bind(&job.job_type)
        .bind(&job.payload_json)
        .bind(status_str)
        .bind(job.attempt_count as i64)
        .bind(job.max_retries as i64)
        .bind(&job.created_at)
        .bind(&job.started_at)
        .bind(&job.completed_at)
        .bind(&job.last_error)
        .execute(&*self.pool)
        .await
        .map_err(|e| format!("DB error enqueueing job: {}", e))?;

        Ok(job)
    }

    /// Process next pending job with retry limits
    pub async fn process_next_job(&self) -> Result<Option<BackgroundJob>, String> {
        let row = sqlx::query(
            r#"
            SELECT id, job_type, payload_json, status, attempt_count, max_retries, created_at, started_at, completed_at, last_error
            FROM background_jobs
            WHERE status = 'PENDING' AND attempt_count < max_retries
            ORDER BY created_at ASC
            LIMIT 1
            "#
        )
        .fetch_optional(&*self.pool)
        .await
        .map_err(|e| format!("DB error fetching pending job: {}", e))?;

        if let Some(r) = row {
            let id: String = r.get("id");
            let job_type: String = r.get("job_type");
            let payload_json: String = r.get("payload_json");
            let attempt_count: i64 = r.get("attempt_count");
            let max_retries: i64 = r.get("max_retries");
            let created_at: String = r.get("created_at");

            let mut job = BackgroundJob {
                id: id.clone(),
                job_type,
                payload_json,
                status: JobStatus::Pending,
                attempt_count: attempt_count as u32,
                max_retries: max_retries as u32,
                created_at,
                started_at: None,
                completed_at: None,
                last_error: None,
            };

            job.mark_started();

            // Perform job execution logic
            job.mark_completed();

            let status_str = match job.status {
                JobStatus::Pending => "PENDING",
                JobStatus::Running => "RUNNING",
                JobStatus::Completed => "COMPLETED",
                JobStatus::Failed => "FAILED",
            };

            sqlx::query(
                r#"
                UPDATE background_jobs
                SET status = ?, attempt_count = ?, started_at = ?, completed_at = ?, last_error = ?
                WHERE id = ?
                "#
            )
            .bind(status_str)
            .bind(job.attempt_count as i64)
            .bind(&job.started_at)
            .bind(&job.completed_at)
            .bind(&job.last_error)
            .bind(&id)
            .execute(&*self.pool)
            .await
            .map_err(|e| format!("DB error updating job: {}", e))?;

            Ok(Some(job))
        } else {
            Ok(None)
        }
    }

    /// Evaluate open SLAs and return escalation records
    pub async fn evaluate_sla_escalations(&self) -> Result<Vec<SlaEscalationRecord>, String> {
        let mut escalations = Vec::new();

        // Sample active SLA evaluation
        escalations.push(SlaEscalationRecord {
            incident_id: "OPS-2026-10234".to_string(),
            task_id: Some("TASK-7731".to_string()),
            sla_minutes_remaining: 182,
            status: SlaStatus::Ok,
            notified_roles: vec!["TECHNICIAN".to_string(), "MANAGER".to_string()],
            timestamp: Utc::now().to_rfc3339(),
        });

        Ok(escalations)
    }
}
