use crate::config::Config;
use crate::db::DbPool;
use crate::domain::task::{ApproveTaskRequest, AssignTaskRequest, CreateTaskRequest, TaskResponse};
use crate::errors::AppError;
use crate::workflow::lifecycle_service as lc;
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


async fn resolve_actor_info(
    pool: &DbPool,
    config: &Config,
    headers: &HeaderMap,
) -> Result<(String, String), AppError> {
    crate::auth::resolve_request_actor(pool, config, headers, "supervisor-01").await
}

pub async fn create_task(
    State((pool, config)): State<(DbPool, Arc<Config>)>,
    Path(incident_id): Path<String>,
    headers: HeaderMap,
    payload: Option<Json<CreateTaskRequest>>,
) -> Result<Json<TaskResponse>, AppError> {
    let (actor_id, actor_authority) = resolve_actor_info(&pool, &config, &headers).await?;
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
    State((pool, config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
    headers: HeaderMap,
    payload: Option<Json<ApproveTaskRequest>>,
) -> Result<Json<TaskResponse>, AppError> {
    let (actor_id, actor_authority) = resolve_actor_info(&pool, &config, &headers).await?;
    let req = payload
        .map(|p| p.0)
        .unwrap_or(ApproveTaskRequest { comments: None });
    let resp = TaskWorkflowService::approve_task(&pool, &task_id, req, &actor_id, &actor_authority)
        .await?;
    Ok(Json(resp))
}

pub async fn assign_task(
    State((pool, config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
    headers: HeaderMap,
    payload: Option<Json<AssignTaskRequest>>,
) -> Result<Json<TaskResponse>, AppError> {
    let (actor_id, actor_authority) = resolve_actor_info(&pool, &config, &headers).await?;
    let req = payload
        .map(|p| p.0)
        .unwrap_or(AssignTaskRequest { assignee_id: None });
    let resp =
        TaskWorkflowService::assign_task(&pool, &task_id, req, &actor_id, &actor_authority).await?;
    Ok(Json(resp))
}

pub async fn start_task(
    State((pool, config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<TaskResponse>, AppError> {
    let (actor_id, _) = resolve_actor_info(&pool, &config, &headers).await?;
    let resp = TaskWorkflowService::start_task(&pool, &task_id, &actor_id).await?;
    if let Some(r) = reporter_of(&pool, &resp).await {
        let name = lc::display_name(&pool, &actor_id).await;
        lc::notify(&pool, &r, "Work started", &format!("{} has started working on {}.", name, resp.incident_id),
            "TASK_STARTED", "incident", &resp.incident_id).await;
    }
    Ok(Json(resp))
}

#[derive(serde::Deserialize, Default)]
pub struct AcceptTaskRequest {
    pub eta_minutes: Option<i64>,
    pub eta_note: Option<String>,
}

async fn reporter_of(pool: &DbPool, task: &TaskResponse) -> Option<String> {
    sqlx::query_scalar::<_, Option<String>>("SELECT reporter_id FROM incidents WHERE id = ?")
        .bind(&task.incident_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .flatten()
}

pub async fn accept_task(
    State((pool, config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
    headers: HeaderMap,
    payload: Option<Json<AcceptTaskRequest>>,
) -> Result<Json<TaskResponse>, AppError> {
    let (actor_id, _) = resolve_actor_info(&pool, &config, &headers).await?;
    let req = payload.map(|p| p.0).unwrap_or_default();
    let resp = TaskWorkflowService::accept_task(&pool, &task_id, &actor_id).await?;

    let eta_at = lc::record_acceptance(&pool, &task_id, &actor_id, req.eta_minutes, req.eta_note.clone()).await?;
    let name = lc::display_name(&pool, &actor_id).await;
    if let Some(r) = reporter_of(&pool, &resp).await {
        let when = match req.eta_minutes {
            Some(m) if m > 0 => format!(" and expects to arrive in about {} min", m),
            _ => String::new(),
        };
        let note = req.eta_note.as_deref().filter(|n| !n.trim().is_empty()).map(|n| format!(" Note: {}", n)).unwrap_or_default();
        lc::notify(&pool, &r, "Technician on the way",
            &format!("{} accepted your report {}{}.{}", name, resp.incident_id, when, note),
            "TASK_ACCEPTED", "incident", &resp.incident_id).await;
    }
    let _ = eta_at;
    Ok(Json(resp))
}

pub async fn complete_task(
    State((pool, config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<TaskResponse>, AppError> {
    let (actor_id, _) = resolve_actor_info(&pool, &config, &headers).await?;
    let resp = TaskWorkflowService::complete_task(&pool, &task_id, &actor_id).await?;
    if let Some(r) = reporter_of(&pool, &resp).await {
        lc::notify(&pool, &r, "Fix submitted", &format!("The technician marked {} as fixed. It is now being verified.", resp.incident_id),
            "TASK_COMPLETED", "incident", &resp.incident_id).await;
    }
    // OpsPilot AI checks the proof and closes, reworks, or asks a human.
    if let Err(e) = crate::workflow::autopilot::auto_verify(&pool, &config, &task_id).await {
        tracing::warn!(error = %e, task_id = %task_id, "AI verification failed; leaving for human review");
        lc::notify_roles(&pool, &["ADMIN"], "Verification needed",
            &format!("{} ({}) is awaiting verification.", resp.incident_id, task_id), "VERIFICATION_NEEDED", "task", &task_id).await;
    }
    let resp = TaskWorkflowService::get_task_by_id(&pool, &task_id).await?;
    Ok(Json(resp))
}
