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
    domain::predictive_maintenance::*,
    workflow::predictive_maintenance_service::PredictiveMaintenanceService,
};

/// GET /api/v1/predictive-maintenance/overview
pub async fn get_predictive_overview(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<PredictiveMaintenanceOverviewResponse>, (StatusCode, String)> {
    let service = PredictiveMaintenanceService::new(Arc::new(pool));
    match service.get_predictive_overview("default_org").await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to get predictive overview: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/predictive-maintenance/health/:asset_id
pub async fn get_asset_health(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(asset_id): Path<String>,
) -> Result<Json<AssetHealth>, (StatusCode, String)> {
    let service = PredictiveMaintenanceService::new(Arc::new(pool));
    match service.get_asset_health(&asset_id, "default_org").await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to get asset health: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/predictive-maintenance/trend/:asset_id/:metric
pub async fn analyze_telemetry_trend(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path((asset_id, metric)): Path<(String, String)>,
) -> Result<Json<TelemetryTrend>, (StatusCode, String)> {
    let service = PredictiveMaintenanceService::new(Arc::new(pool));
    match service.analyze_telemetry_trend(&asset_id, &metric, 30).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to analyze telemetry trend: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/predictive-maintenance/risk-signal/:asset_id
pub async fn evaluate_failure_risk_signal(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(asset_id): Path<String>,
) -> Result<Json<FailureRiskSignal>, (StatusCode, String)> {
    let service = PredictiveMaintenanceService::new(Arc::new(pool));
    match service.evaluate_failure_risk_signal(&asset_id, "default_org").await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to evaluate failure risk signal: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/predictive-maintenance/recommendation/:asset_id
pub async fn generate_governed_recommendation(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(asset_id): Path<String>,
) -> Result<Json<PredictiveMaintenanceRecommendation>, (StatusCode, String)> {
    let service = PredictiveMaintenanceService::new(Arc::new(pool));
    match service.generate_governed_recommendation(&asset_id, "default_org").await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to generate recommendation: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/predictive-maintenance/history/:asset_id
pub async fn get_maintenance_history(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(asset_id): Path<String>,
) -> Result<Json<Vec<MaintenanceHistoryEntry>>, (StatusCode, String)> {
    let service = PredictiveMaintenanceService::new(Arc::new(pool));
    match service.get_maintenance_history(&asset_id).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to get maintenance history: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/predictive-maintenance/history
pub async fn record_maintenance_history(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<MaintenanceHistoryEntry>,
) -> Result<Json<MaintenanceHistoryEntry>, (StatusCode, String)> {
    let service = PredictiveMaintenanceService::new(Arc::new(pool));
    match service.record_maintenance_history(req).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to record maintenance history: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/predictive-maintenance/what-if/:asset_id
pub async fn run_what_if_maintenance_simulation(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(asset_id): Path<String>,
) -> Result<Json<WhatIfMaintenanceSimulationResult>, (StatusCode, String)> {
    let service = PredictiveMaintenanceService::new(Arc::new(pool));
    match service.run_what_if_maintenance_simulation(&asset_id).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to run what-if simulation: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}
