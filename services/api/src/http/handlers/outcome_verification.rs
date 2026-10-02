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
    domain::outcome_verification::*,
    workflow::outcome_verification_service::OutcomeVerificationService,
};

/// GET /api/v1/outcome/overview
pub async fn get_outcome_overview(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<OutcomeOverviewResponse>, (StatusCode, String)> {
    let service = OutcomeVerificationService::new(Arc::new(pool));
    match service.get_outcome_overview("default_org").await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to get outcome overview: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/outcome/incidents/:id/verification
pub async fn check_verification_readiness(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
) -> Result<Json<VerificationRecord>, (StatusCode, String)> {
    let service = OutcomeVerificationService::new(Arc::new(pool));
    match service.check_verification_readiness(&id).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to check verification readiness: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

#[derive(serde::Deserialize)]
pub struct EvaluateVerificationInput {
    pub incident_id: String,
    pub verifier_id: Option<String>,
}

/// POST /api/v1/outcome/verify
pub async fn evaluate_verification(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(input): Json<EvaluateVerificationInput>,
) -> Result<Json<VerificationRecord>, (StatusCode, String)> {
    let service = OutcomeVerificationService::new(Arc::new(pool));
    let verifier = input.verifier_id.unwrap_or_else(|| "supervisor-ravi".to_string());
    match service.evaluate_verification(&input.incident_id, &verifier).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to evaluate verification: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

#[derive(serde::Deserialize)]
pub struct DecisionInput {
    pub rationale: Option<String>,
    pub user_id: Option<String>,
}

use crate::auth::AuthenticatedActor;

/// POST /api/v1/outcome/:id/approve
/// POST /api/v1/outcome/:id/close
pub async fn close_incident(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    actor: AuthenticatedActor,
    Path(id): Path<String>,
    Json(input): Json<DecisionInput>,
) -> Result<Json<ClosureDecision>, (StatusCode, String)> {
    actor.require_roles(&["SUPERVISOR", "ADMIN"])?;
    let service = OutcomeVerificationService::new(Arc::new(pool));
    let rationale = input.rationale.unwrap_or_else(|| "Approved closure after verification PASSED.".to_string());
    let user = input.user_id.unwrap_or_else(|| actor.user_id.clone());
    match service.close_incident(&id, &rationale, &user).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to close incident: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/outcome/:id/reject
pub async fn reject_closure(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    actor: AuthenticatedActor,
    Path(id): Path<String>,
    Json(input): Json<DecisionInput>,
) -> Result<Json<ClosureDecision>, (StatusCode, String)> {
    actor.require_roles(&["SUPERVISOR", "ADMIN"])?;
    let service = OutcomeVerificationService::new(Arc::new(pool));
    let rationale = input.rationale.unwrap_or_else(|| "Rejected closure; additional evidence required.".to_string());
    let user = input.user_id.unwrap_or_else(|| actor.user_id.clone());
    match service.request_rework(&id, &rationale, &user).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to reject closure: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/outcome/:id/rework
pub async fn request_rework(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    actor: AuthenticatedActor,
    Path(id): Path<String>,
    Json(input): Json<DecisionInput>,
) -> Result<Json<ClosureDecision>, (StatusCode, String)> {
    actor.require_roles(&["SUPERVISOR", "ADMIN"])?;
    let service = OutcomeVerificationService::new(Arc::new(pool));
    let reason = input.rationale.unwrap_or_else(|| "Rework requested due to incomplete field drain flush.".to_string());
    let user = input.user_id.unwrap_or_else(|| actor.user_id.clone());
    match service.request_rework(&id, &reason, &user).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to request rework: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/outcome/:id/reopen
pub async fn reopen_incident(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    actor: AuthenticatedActor,
    Path(id): Path<String>,
    Json(input): Json<DecisionInput>,
) -> Result<Json<ClosureDecision>, (StatusCode, String)> {
    actor.require_roles(&["SUPERVISOR", "ADMIN"])?;
    let service = OutcomeVerificationService::new(Arc::new(pool));
    let reason = input.rationale.unwrap_or_else(|| "Reopened due to recurring moisture reading.".to_string());
    let user = input.user_id.unwrap_or_else(|| actor.user_id.clone());
    match service.reopen_incident(&id, &reason, &user).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to reopen incident: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/outcome/incidents/:id/timeline
pub async fn get_incident_verification_timeline(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
) -> Result<Json<VerificationRecord>, (StatusCode, String)> {
    let service = OutcomeVerificationService::new(Arc::new(pool));
    match service.check_verification_readiness(&id).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to get timeline: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/outcome/assets/:id/history
pub async fn get_asset_outcome_history(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(_id): Path<String>,
) -> Result<Json<OutcomeOverviewResponse>, (StatusCode, String)> {
    let service = OutcomeVerificationService::new(Arc::new(pool));
    match service.get_outcome_overview("default_org").await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to get asset outcome history: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

#[derive(serde::Deserialize)]
pub struct WhatIfClosureInput {
    pub incident_id: String,
}

/// POST /api/v1/outcome/what-if-closure
pub async fn run_what_if_closure(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(input): Json<WhatIfClosureInput>,
) -> Result<Json<WhatIfClosureSimulationResult>, (StatusCode, String)> {
    let service = OutcomeVerificationService::new(Arc::new(pool));
    match service.run_what_if_closure_simulation(&input.incident_id).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to run what-if closure simulation: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}
