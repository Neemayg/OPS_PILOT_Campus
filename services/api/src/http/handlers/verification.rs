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

async fn resolve_actor_info(pool: &DbPool, headers: &HeaderMap) -> (String, String) {
    let raw_actor_id = headers
        .get("x-actor-id")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("supervisor-01");

    match crate::workflow::user_service::UserService::resolve_actor(pool, raw_actor_id).await {
        Ok(user) => (user.id, user.role),
        Err(_) => (raw_actor_id.to_string(), "SUPERVISOR".to_string()),
    }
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
    let (actor_id, actor_authority) = resolve_actor_info(&pool, &headers).await;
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
    let (actor_id, actor_authority) = resolve_actor_info(&pool, &headers).await;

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
