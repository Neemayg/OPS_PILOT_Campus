use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use std::sync::Arc;
use tracing::error;

use crate::{
    config::Config,
    db::DbPool,
    domain::field_execution::*,
    workflow::field_execution_service::FieldExecutionService,
};

/// GET /api/v1/field/overview
pub async fn get_field_execution_overview(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<FieldExecutionOverviewResponse>, (StatusCode, String)> {
    let service = FieldExecutionService::new(Arc::new(pool));
    match service.get_field_execution_overview("default_org").await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to get field overview: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/field/context/:task_id
pub async fn get_task_context_pack(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
) -> Result<Json<TaskContextPack>, (StatusCode, String)> {
    let service = FieldExecutionService::new(Arc::new(pool));
    match service.get_task_context_pack(&task_id).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to get task context pack: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

#[derive(serde::Deserialize)]
pub struct UpdateSopStepInput {
    pub task_id: String,
    pub step_number: usize,
    pub is_completed: bool,
    pub technician_id: Option<String>,
}

/// POST /api/v1/field/sop-step
pub async fn update_sop_step_status(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(input): Json<UpdateSopStepInput>,
) -> Result<Json<SopStep>, (StatusCode, String)> {
    let service = FieldExecutionService::new(Arc::new(pool));
    let tech = input.technician_id.unwrap_or_else(|| "Dave Miller".to_string());
    match service.update_sop_step_status(&input.task_id, input.step_number, input.is_completed, &tech).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to update SOP step status: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/field/evidence
pub async fn submit_field_evidence(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(item): Json<FieldEvidenceItem>,
) -> Result<Json<FieldEvidenceItem>, (StatusCode, String)> {
    let service = FieldExecutionService::new(Arc::new(pool));
    match service.submit_field_evidence(item).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to submit field evidence: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/field/copilot
pub async fn query_field_copilot(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<CopilotQueryRequest>,
) -> Result<Json<CopilotQueryResponse>, (StatusCode, String)> {
    let service = FieldExecutionService::new(Arc::new(pool));
    match service.query_field_copilot(req).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to query copilot: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/field/deviation
pub async fn report_field_deviation(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(dev): Json<FieldExecutionDeviation>,
) -> Result<Json<FieldExecutionDeviation>, (StatusCode, String)> {
    let service = FieldExecutionService::new(Arc::new(pool));
    match service.report_field_deviation(dev).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to report deviation: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/field/deviation/review
pub async fn review_field_deviation(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<ReviewDeviationRequest>,
) -> Result<Json<FieldExecutionDeviation>, (StatusCode, String)> {
    let service = FieldExecutionService::new(Arc::new(pool));
    match service.review_field_deviation(req).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to review deviation: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/field/verification-readiness/:task_id
pub async fn check_verification_readiness(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
) -> Result<Json<TaskVerificationReadiness>, (StatusCode, String)> {
    let service = FieldExecutionService::new(Arc::new(pool));
    match service.check_verification_readiness(&task_id).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to check verification readiness: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}
