use crate::db::DbPool;
use crate::domain::incident::Incident;
use crate::domain::memory::{AssetHistoryResponse, LocationHistoryResponse, RecurrenceInfo};
use crate::domain::outcome::{OutcomeResponse, OutcomeRow};
use crate::domain::task::{TaskResponse, TaskRow};
use crate::domain::verification::{VerificationResponse, VerificationRow};
use crate::errors::AppError;
use crate::workflow::task_service::TaskWorkflowService;
use serde_json::json;

pub struct OperationalMemoryService;

impl OperationalMemoryService {
    pub async fn get_asset_history(
        pool: &DbPool,
        asset_id: &str,
    ) -> Result<AssetHistoryResponse, AppError> {
        let incidents = sqlx::query_as::<_, Incident>(
            "SELECT id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at FROM incidents WHERE asset_id = ? ORDER BY created_at DESC",
        )
        .bind(asset_id)
        .fetch_all(pool)
        .await?;

        let mut tasks: Vec<TaskResponse> = Vec::new();
        let mut verifications: Vec<VerificationResponse> = Vec::new();
        let mut outcomes: Vec<OutcomeResponse> = Vec::new();
        let mut total_reworks: usize = 0;

        for inc in &incidents {
            let inc_tasks =
                sqlx::query_as::<_, TaskRow>("SELECT * FROM tasks WHERE incident_id = ?")
                    .bind(&inc.id)
                    .fetch_all(pool)
                    .await?;

            for t_row in inc_tasks {
                if let Ok(t_resp) = TaskWorkflowService::get_task_by_id(pool, &t_row.id).await {
                    tasks.push(t_resp);
                }
            }

            let inc_verifs = sqlx::query_as::<_, VerificationRow>(
                "SELECT * FROM verifications WHERE incident_id = ? ORDER BY created_at DESC",
            )
            .bind(&inc.id)
            .fetch_all(pool)
            .await?;

            for v in inc_verifs {
                if v.result == "REWORK_REQUIRED" {
                    total_reworks += 1;
                }
                verifications.push(v.into());
            }

            let inc_outcomes = sqlx::query_as::<_, OutcomeRow>(
                "SELECT * FROM outcomes WHERE incident_id = ? ORDER BY created_at DESC",
            )
            .bind(&inc.id)
            .fetch_all(pool)
            .await?;

            for o in inc_outcomes {
                outcomes.push(o.into());
            }
        }

        let total_incidents = incidents.len();

        Ok(AssetHistoryResponse {
            asset_id: asset_id.to_string(),
            incidents,
            tasks,
            verifications,
            outcomes,
            total_incidents,
            total_reworks,
        })
    }

    pub async fn get_location_history(
        pool: &DbPool,
        location_id: &str,
    ) -> Result<LocationHistoryResponse, AppError> {
        let incidents = sqlx::query_as::<_, Incident>(
            "SELECT id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at FROM incidents WHERE location_id = ? ORDER BY created_at DESC",
        )
        .bind(location_id)
        .fetch_all(pool)
        .await?;

        let mut tasks: Vec<TaskResponse> = Vec::new();
        let mut verifications: Vec<VerificationResponse> = Vec::new();
        let mut outcomes: Vec<OutcomeResponse> = Vec::new();
        let mut total_reworks: usize = 0;

        for inc in &incidents {
            let inc_tasks =
                sqlx::query_as::<_, TaskRow>("SELECT * FROM tasks WHERE incident_id = ?")
                    .bind(&inc.id)
                    .fetch_all(pool)
                    .await?;

            for t_row in inc_tasks {
                if let Ok(t_resp) = TaskWorkflowService::get_task_by_id(pool, &t_row.id).await {
                    tasks.push(t_resp);
                }
            }

            let inc_verifs = sqlx::query_as::<_, VerificationRow>(
                "SELECT * FROM verifications WHERE incident_id = ? ORDER BY created_at DESC",
            )
            .bind(&inc.id)
            .fetch_all(pool)
            .await?;

            for v in inc_verifs {
                if v.result == "REWORK_REQUIRED" {
                    total_reworks += 1;
                }
                verifications.push(v.into());
            }

            let inc_outcomes = sqlx::query_as::<_, OutcomeRow>(
                "SELECT * FROM outcomes WHERE incident_id = ? ORDER BY created_at DESC",
            )
            .bind(&inc.id)
            .fetch_all(pool)
            .await?;

            for o in inc_outcomes {
                outcomes.push(o.into());
            }
        }

        let total_incidents = incidents.len();

        Ok(LocationHistoryResponse {
            location_id: location_id.to_string(),
            incidents,
            tasks,
            verifications,
            outcomes,
            total_incidents,
            total_reworks,
        })
    }

    pub async fn get_technician_history(
        pool: &DbPool,
        technician_id: &str,
    ) -> Result<serde_json::Value, AppError> {
        let task_rows = sqlx::query_as::<_, TaskRow>(
            "SELECT * FROM tasks WHERE assigned_to = ? ORDER BY created_at DESC",
        )
        .bind(technician_id)
        .fetch_all(pool)
        .await?;

        let mut tasks: Vec<TaskResponse> = Vec::new();
        for r in &task_rows {
            if let Ok(resp) = TaskWorkflowService::get_task_by_id(pool, &r.id).await {
                tasks.push(resp);
            }
        }

        let completed_count = tasks
            .iter()
            .filter(|t| t.status == "awaiting_verification" || t.status == "verified")
            .count();
        let verified_count = tasks.iter().filter(|t| t.status == "verified").count();

        Ok(json!({
            "technician_id": technician_id,
            "total_assigned_tasks": tasks.len(),
            "completed_tasks": completed_count,
            "verified_tasks": verified_count,
            "tasks": tasks,
        }))
    }

    pub async fn get_rework_history(pool: &DbPool) -> Result<serde_json::Value, AppError> {
        let rework_verifs = sqlx::query_as::<_, VerificationRow>(
            "SELECT * FROM verifications WHERE result = 'REWORK_REQUIRED' ORDER BY created_at DESC",
        )
        .fetch_all(pool)
        .await?;

        let verif_resps: Vec<VerificationResponse> =
            rework_verifs.into_iter().map(|v| v.into()).collect();
        let count = verif_resps.len();

        Ok(json!({
            "total_reworks": count,
            "rework_verifications": verif_resps,
        }))
    }

    pub async fn get_recurrence_info(
        pool: &DbPool,
        incident_id: &str,
    ) -> Result<RecurrenceInfo, AppError> {
        let incident = sqlx::query_as::<_, Incident>(
            "SELECT id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at FROM incidents WHERE id = ?",
        )
        .bind(incident_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("INCIDENT_NOT_FOUND: Incident {} not found", incident_id)))?;

        let mut prior_incident_ids: Vec<String> = Vec::new();
        let mut recurrence_type = "none".to_string();

        if let Some(ref asset) = incident.asset_id {
            let prior: Vec<String> = sqlx::query_scalar(
                "SELECT id FROM incidents WHERE asset_id = ? AND id != ? AND created_at < ? ORDER BY created_at DESC",
            )
            .bind(asset)
            .bind(incident_id)
            .bind(&incident.created_at)
            .fetch_all(pool)
            .await?;

            if !prior.is_empty() {
                prior_incident_ids = prior;
                recurrence_type = "asset".to_string();
            }
        }

        if prior_incident_ids.is_empty() {
            if let Some(ref loc) = incident.location_id {
                let prior: Vec<String> = sqlx::query_scalar(
                    "SELECT id FROM incidents WHERE location_id = ? AND id != ? AND created_at < ? ORDER BY created_at DESC",
                )
                .bind(loc)
                .bind(incident_id)
                .bind(&incident.created_at)
                .fetch_all(pool)
                .await?;

                if !prior.is_empty() {
                    prior_incident_ids = prior;
                    recurrence_type = "location".to_string();
                }
            }
        }

        let is_repeat = !prior_incident_ids.is_empty();
        let repeat_count = prior_incident_ids.len();

        Ok(RecurrenceInfo {
            incident_id: incident_id.to_string(),
            is_repeat,
            repeat_count,
            prior_incident_ids,
            recurrence_type,
        })
    }
}
