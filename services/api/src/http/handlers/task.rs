use crate::config::Config;
use crate::db::DbPool;
use crate::domain::task::{ApproveTaskRequest, AssignTaskRequest, CreateTaskRequest, TaskResponse};
use crate::errors::AppError;
use crate::workflow::task_service::TaskWorkflowService;
use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use std::sync::Arc;

#[derive(Deserialize)]
pub struct TaskListQuery {
    pub incident_id: Option<String>,
    pub status: Option<String>,
    pub assigned_to: Option<String>,
}

use crate::workflow::user_service::UserService;

async fn resolve_actor_info(pool: &DbPool, headers: &HeaderMap) -> (String, String) {
    let raw_actor_id = headers
        .get("x-actor-id")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("supervisor-01");

    match UserService::resolve_actor(pool, raw_actor_id).await {
        Ok(user) => (user.id, user.role),
        Err(_) => (raw_actor_id.to_string(), "SUPERVISOR".to_string()),
    }
}

pub async fn create_task(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(incident_id): Path<String>,
    headers: HeaderMap,
    payload: Option<Json<CreateTaskRequest>>,
) -> Result<Json<TaskResponse>, AppError> {
    let (actor_id, actor_authority) = resolve_actor_info(&pool, &headers).await;
    let req = payload.map(|p| p.0).unwrap_or(CreateTaskRequest {
        title: None,
        description: None,
    });
    let resp = TaskWorkflowService::create_task_for_incident(
        &pool,
        &incident_id,
        req,
        &actor_id,
        &actor_authority,
    )
    .await?;
    Ok(Json(resp))
}

pub async fn get_task(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
) -> Result<Json<TaskResponse>, AppError> {
    let resp = TaskWorkflowService::get_task_by_id(&pool, &task_id).await?;
    Ok(Json(resp))
}

pub async fn list_tasks(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Query(query): Query<TaskListQuery>,
) -> Result<Json<Vec<TaskResponse>>, AppError> {
    let resp = TaskWorkflowService::list_tasks(
        &pool,
        query.incident_id.as_deref(),
        query.status.as_deref(),
        query.assigned_to.as_deref(),
    )
    .await?;
    Ok(Json(resp))
}

pub async fn approve_task(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
    headers: HeaderMap,
    payload: Option<Json<ApproveTaskRequest>>,
) -> Result<Json<TaskResponse>, AppError> {
    let (actor_id, actor_authority) = resolve_actor_info(&pool, &headers).await;
    let req = payload
        .map(|p| p.0)
        .unwrap_or(ApproveTaskRequest { comments: None });
    let resp = TaskWorkflowService::approve_task(&pool, &task_id, req, &actor_id, &actor_authority)
        .await?;
    Ok(Json(resp))
}

pub async fn assign_task(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
    headers: HeaderMap,
    payload: Option<Json<AssignTaskRequest>>,
) -> Result<Json<TaskResponse>, AppError> {
    let (actor_id, actor_authority) = resolve_actor_info(&pool, &headers).await;
    let req = payload
        .map(|p| p.0)
        .unwrap_or(AssignTaskRequest { assignee_id: None });
    let resp =
        TaskWorkflowService::assign_task(&pool, &task_id, req, &actor_id, &actor_authority).await?;
    Ok(Json(resp))
}

pub async fn start_task(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<TaskResponse>, AppError> {
    let (actor_id, _) = resolve_actor_info(&pool, &headers).await;
    let resp = TaskWorkflowService::start_task(&pool, &task_id, &actor_id).await?;
    Ok(Json(resp))
}

pub async fn accept_task(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<TaskResponse>, AppError> {
    let (actor_id, _) = resolve_actor_info(&pool, &headers).await;
    let resp = TaskWorkflowService::accept_task(&pool, &task_id, &actor_id).await?;
    Ok(Json(resp))
}

pub async fn complete_task(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<TaskResponse>, AppError> {
    let (actor_id, _) = resolve_actor_info(&pool, &headers).await;
    let resp = TaskWorkflowService::complete_task(&pool, &task_id, &actor_id).await?;
    Ok(Json(resp))
}
