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

fn get_actor_info(headers: &HeaderMap) -> (String, String) {
    let actor_id = headers
        .get("x-actor-id")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("supervisor-01")
        .to_string();

    let actor_authority = headers
        .get("x-actor-authority")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("SUPERVISOR")
        .to_string();

    (actor_id, actor_authority)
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
    let (actor_id, actor_authority) = get_actor_info(&headers);
    let comments = payload.and_then(|p| p.0.comments);

    let resp = VerificationWorkflowService::verify_task_approval(
        &pool,
        &config,
        &task_id,
        comments,
        &actor_id,
        &actor_authority,
    )
    .await?;

    Ok(Json(resp))
}

pub async fn request_rework(
    State((pool, config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<ReworkRequest>,
) -> Result<Json<TaskResponse>, AppError> {
    let (actor_id, actor_authority) = get_actor_info(&headers);

    let resp = VerificationWorkflowService::request_rework(
        &pool,
        &config,
        &task_id,
        &payload.reason,
        &actor_id,
        &actor_authority,
    )
    .await?;

    Ok(Json(resp))
}
