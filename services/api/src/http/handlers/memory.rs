use crate::config::Config;
use crate::db::DbPool;
use crate::domain::memory::{
    AssetHistoryResponse, IncidentReplayResponse, LocationHistoryResponse, RecurrenceInfo,
};
use crate::domain::outcome::OutcomeResponse;
use crate::errors::AppError;
use crate::workflow::memory_service::OperationalMemoryService;
use crate::workflow::outcome_service::OutcomeService;
use crate::workflow::replay_service::AuditReplayService;
use axum::{
    extract::{Path, State},
    Json,
};
use std::sync::Arc;

pub async fn get_incident_replay(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(incident_id): Path<String>,
) -> Result<Json<IncidentReplayResponse>, AppError> {
    let resp = AuditReplayService::get_incident_replay(&pool, &incident_id).await?;
    Ok(Json(resp))
}

pub async fn get_incident_outcome(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(incident_id): Path<String>,
) -> Result<Json<OutcomeResponse>, AppError> {
    let resp = OutcomeService::get_outcome_by_incident_id(&pool, &incident_id).await?;
    Ok(Json(resp))
}

pub async fn get_task_outcome(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
) -> Result<Json<OutcomeResponse>, AppError> {
    let resp = OutcomeService::get_outcome_by_task_id(&pool, &task_id).await?;
    Ok(Json(resp))
}

pub async fn get_asset_history(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(asset_id): Path<String>,
) -> Result<Json<AssetHistoryResponse>, AppError> {
    let resp = OperationalMemoryService::get_asset_history(&pool, &asset_id).await?;
    Ok(Json(resp))
}

pub async fn get_location_history(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(location_id): Path<String>,
) -> Result<Json<LocationHistoryResponse>, AppError> {
    let resp = OperationalMemoryService::get_location_history(&pool, &location_id).await?;
    Ok(Json(resp))
}

pub async fn get_technician_history(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(technician_id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let resp = OperationalMemoryService::get_technician_history(&pool, &technician_id).await?;
    Ok(Json(resp))
}

pub async fn get_recurrence_info(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(incident_id): Path<String>,
) -> Result<Json<RecurrenceInfo>, AppError> {
    let resp = OperationalMemoryService::get_recurrence_info(&pool, &incident_id).await?;
    Ok(Json(resp))
}
