use crate::auth::AuthenticatedActor;
use crate::config::Config;
use crate::db::DbPool;
use crate::domain::automation::*;
use crate::errors::AppError;
use crate::workflow::automation_service::GovernedAutomationService;
use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;
use std::sync::Arc;

#[derive(Debug, Deserialize)]
pub struct MemoryQueryParams {
    pub entity_type: Option<String>,
    pub entity_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ExecuteRecommendationPayload {
    pub recommendation_id: String,
}

pub async fn get_automation_overview(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<GovernedAutomationOverviewResponse>, AppError> {
    let resp = GovernedAutomationService::get_overview(&pool).await?;
    Ok(Json(resp))
}

pub async fn get_automation_rules(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<AutomationRule>>, AppError> {
    let resp = GovernedAutomationService::get_rules(&pool).await?;
    Ok(Json(resp))
}

pub async fn get_automation_executions(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<AutomationExecution>>, AppError> {
    let resp = GovernedAutomationService::get_executions(&pool).await?;
    Ok(Json(resp))
}

pub async fn execute_recommendation(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    actor: Option<AuthenticatedActor>,
    Json(payload): Json<ExecuteRecommendationPayload>,
) -> Result<Json<AutomationExecution>, AppError> {
    let actor_id = actor.as_ref().map(|u| u.user_id.as_str()).unwrap_or("supervisor-01");
    let user_role = actor.as_ref().map(|u| u.role.as_str()).unwrap_or("SUPERVISOR");

    let resp = GovernedAutomationService::execute_automation_recommendation(
        &pool,
        &payload.recommendation_id,
        actor_id,
        user_role,
    )
    .await?;

    Ok(Json(resp))
}

pub async fn approve_execution(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    actor: Option<AuthenticatedActor>,
    Path(id): Path<String>,
) -> Result<Json<AutomationExecution>, AppError> {
    let approver_id = actor.as_ref().map(|u| u.user_id.as_str()).unwrap_or("supervisor-01");

    let resp = GovernedAutomationService::approve_execution(&pool, &id, approver_id).await?;
    Ok(Json(resp))
}

pub async fn dismiss_execution(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    actor: Option<AuthenticatedActor>,
    Path(id): Path<String>,
) -> Result<Json<AutomationExecution>, AppError> {
    let dismissed_by = actor.as_ref().map(|u| u.user_id.as_str()).unwrap_or("supervisor-01");

    let resp = GovernedAutomationService::dismiss_execution(&pool, &id, dismissed_by).await?;
    Ok(Json(resp))
}

pub async fn get_institutional_memories(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Query(params): Query<MemoryQueryParams>,
) -> Result<Json<Vec<InstitutionalMemoryRecord>>, AppError> {
    let resp = GovernedAutomationService::get_institutional_memories(
        &pool,
        params.entity_type.as_deref(),
        params.entity_id.as_deref(),
    )
    .await?;

    Ok(Json(resp))
}
