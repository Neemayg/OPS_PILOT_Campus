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
    domain::state_intelligence::*,
    workflow::state_intelligence_service::StateIntelligenceService,
};

/// GET /api/v1/state/overview
pub async fn get_state_overview(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<StateOverviewResponse>, (StatusCode, String)> {
    let service = StateIntelligenceService::new(Arc::new(pool));
    match service.get_state_overview("default_org").await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to get state overview: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/state/telemetry
pub async fn ingest_telemetry(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<IngestTelemetryRequest>,
) -> Result<Json<TelemetryObservation>, (StatusCode, String)> {
    let service = StateIntelligenceService::new(Arc::new(pool));
    match service.ingest_telemetry(req).await {
        Ok(obs) => Ok(Json(obs)),
        Err(e) => {
            error!("Failed to ingest telemetry: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/state/assets/:id
pub async fn get_asset_digital_state(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
) -> Result<Json<AssetDigitalState>, (StatusCode, String)> {
    let service = StateIntelligenceService::new(Arc::new(pool));
    match service.get_asset_digital_state(&id, "default_org").await {
        Ok(state) => Ok(Json(state)),
        Err(e) => {
            error!("Failed to get asset digital state: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/state/assets/:id/timeline
pub async fn get_state_timeline(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
) -> Result<Json<Vec<StateTransitionStep>>, (StatusCode, String)> {
    let service = StateIntelligenceService::new(Arc::new(pool));
    match service.get_state_transition_timeline(&id).await {
        Ok(steps) => Ok(Json(steps)),
        Err(e) => {
            error!("Failed to get state timeline: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/state/what-if-simulation
pub async fn run_what_if_simulation(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<RunWhatIfSimulationRequest>,
) -> Result<Json<WhatIfStateSimulationResult>, (StatusCode, String)> {
    let service = StateIntelligenceService::new(Arc::new(pool));
    match service.run_what_if_state_simulation(&req.asset_id, req.anomaly_duration_hours).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to run what-if state simulation: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}
