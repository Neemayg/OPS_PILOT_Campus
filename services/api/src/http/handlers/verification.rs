use crate::config::Config;
use crate::db::DbPool;
use crate::domain::task::TaskResponse;
use crate::domain::verification::{ReworkRequest, VerificationRequest, VerificationResponse};
use crate::errors::AppError;
use crate::workflow::verification_service::VerificationWorkflowService;
use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use std::sync::Arc;

async fn resolve_actor_info(
    pool: &DbPool,
    config: &Config,
    headers: &HeaderMap,
) -> Result<(String, String), AppError> {
    crate::auth::resolve_request_actor(pool, config, headers, "supervisor-01").await
}

pub async fn evaluate_verification(
    State((pool, config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
) -> Result<Json<VerificationResponse>, AppError> {
    let resp = VerificationWorkflowService::evaluate_verification(&pool, &config, &task_id).await?;
    Ok(Json(resp))
}

pub async fn verify_task_approval(
    State((pool, config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
    headers: HeaderMap,
    payload: Option<Json<VerificationRequest>>,
) -> Result<Json<TaskResponse>, AppError> {
    let (actor_id, actor_authority) = resolve_actor_info(&pool, &config, &headers).await?;
    let req = payload.map(|p| p.0);
    let override_reason = req.as_ref().and_then(|r| r.override_reason.clone());
    let comments = req.and_then(|r| r.comments).or_else(|| override_reason.as_ref().map(|r| format!("Override: {}", r)));

    let resp = VerificationWorkflowService::verify_task_approval_with_override(
        &pool,
        &config,
        &task_id,
        comments,
        &actor_id,
        &actor_authority,
        override_reason,
    )
    .await?;

    // Close the loop: learn from it, tell reporter + technician, clear AI review items.
    crate::workflow::autopilot::on_verified(&pool, &task_id, &resp.incident_id, resp.assigned_to.as_deref(), false).await;
    crate::workflow::autopilot::resolve_open(&pool, &resp.incident_id, Some("VERIFY"), &actor_id, "verified by human").await;

    Ok(Json(resp))
}

pub async fn request_rework(
    State((pool, config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<ReworkRequest>,
) -> Result<Json<TaskResponse>, AppError> {
    let (actor_id, actor_authority) = resolve_actor_info(&pool, &config, &headers).await?;

    let resp = VerificationWorkflowService::request_rework(
        &pool,
        &config,
        &task_id,
        &payload.reason,
        &actor_id,
        &actor_authority,
    )
    .await?;

    crate::workflow::autopilot::resolve_open(&pool, &resp.incident_id, Some("VERIFY"), &actor_id, "rework by human").await;
    if let Some(t) = &resp.assigned_to {
        crate::workflow::lifecycle_service::notify(&pool, t, "Rework requested",
            &format!("{} needs more work: {}", resp.incident_id, payload.reason), "TASK_REWORK", "task", &task_id).await;
    }

    Ok(Json(resp))
}
