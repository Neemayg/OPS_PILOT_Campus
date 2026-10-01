use crate::config::Config;
use crate::db::DbPool;
use crate::domain::predictive::*;
use crate::errors::AppError;
use crate::workflow::predictive_service::PredictiveOperationsService;
use axum::{
    extract::{Path, State},
    Json,
};
use std::sync::Arc;

pub async fn get_command_center_overview(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<CommandCenterOverviewResponse>, AppError> {
    let resp = PredictiveOperationsService::get_command_center_overview(&pool).await?;
    Ok(Json(resp))
}

pub async fn get_recurrence_patterns(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<RecurrencePattern>>, AppError> {
    let resp = PredictiveOperationsService::get_recurrence_patterns(&pool).await?;
    Ok(Json(resp))
}

pub async fn get_asset_risk_signals(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<AssetRiskSignal>>, AppError> {
    let resp = PredictiveOperationsService::get_asset_risk_signals(&pool).await?;
    Ok(Json(resp))
}

pub async fn get_operational_hotspots(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<OperationalHotspot>>, AppError> {
    let resp = PredictiveOperationsService::get_operational_hotspots(&pool).await?;
    Ok(Json(resp))
}

pub async fn get_sla_risk_alerts(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<SlaRiskAlert>>, AppError> {
    let resp = PredictiveOperationsService::get_sla_risk_alerts(&pool).await?;
    Ok(Json(resp))
}

pub async fn get_workload_context(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<WorkloadContext>, AppError> {
    let resp = PredictiveOperationsService::get_workload_context(&pool).await?;
    Ok(Json(resp))
}

pub async fn get_proactive_recommendations(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<ProactiveRecommendation>>, AppError> {
    let resp = PredictiveOperationsService::get_proactive_recommendations(&pool).await?;
    Ok(Json(resp))
}

pub async fn accept_recommendation(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let resp = PredictiveOperationsService::accept_recommendation(&pool, &id).await?;
    Ok(Json(resp))
}

pub async fn dismiss_recommendation(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let resp = PredictiveOperationsService::dismiss_recommendation(&pool, &id).await?;
    Ok(Json(resp))
}

pub async fn get_predictive_evaluation(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<PredictiveEvaluation>, AppError> {
    let resp = PredictiveOperationsService::get_predictive_evaluation(&pool).await?;
    Ok(Json(resp))
}
