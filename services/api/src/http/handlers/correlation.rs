use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use std::sync::Arc;
use tracing::error;

use crate::{
    config::Config,
    db::DbPool,
    domain::correlation::*,
    workflow::correlation_service::CorrelationService,
};

#[derive(Debug, Deserialize)]
pub struct EvaluateCorrelationBody {
    pub primary_signal_id: String,
    pub secondary_signal_id: String,
    pub primary_tenant_id: String,
    pub secondary_tenant_id: String,
    pub asset_a: Option<String>,
    pub asset_b: Option<String>,
    pub loc_a: Option<String>,
    pub loc_b: Option<String>,
    pub time_a_str: String,
    pub time_b_str: String,
    pub text_a: String,
    pub text_b: String,
}

#[derive(Debug, Deserialize)]
pub struct FuseIncidentsBody {
    pub primary_incident_id: String,
    pub sources: Vec<SourceSignalSummary>,
    pub tenant_id: Option<String>,
}

/// GET /api/v1/correlation/overview
pub async fn get_correlation_overview(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<CorrelationOverviewResponse>, (StatusCode, String)> {
    let service = CorrelationService::new(Arc::new(pool));
    match service.get_correlation_overview("default_org").await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to get correlation overview: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/correlation/evaluate
pub async fn evaluate_correlation(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<EvaluateCorrelationBody>,
) -> Result<Json<SignalCorrelation>, (StatusCode, String)> {
    let service = CorrelationService::new(Arc::new(pool));
    match service
        .evaluate_signal_correlation(
            &req.primary_signal_id,
            &req.secondary_signal_id,
            &req.primary_tenant_id,
            &req.secondary_tenant_id,
            req.asset_a.as_deref(),
            req.asset_b.as_deref(),
            req.loc_a.as_deref(),
            req.loc_b.as_deref(),
            &req.time_a_str,
            &req.time_b_str,
            &req.text_a,
            &req.text_b,
        )
        .await
    {
        Ok(corr) => Ok(Json(corr)),
        Err(e) => {
            error!("Failed to evaluate correlation: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/correlation/fuse
pub async fn fuse_incidents(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<FuseIncidentsBody>,
) -> Result<Json<FusedIncident>, (StatusCode, String)> {
    let service = CorrelationService::new(Arc::new(pool));
    let tenant_id = req.tenant_id.unwrap_or_else(|| "default_org".to_string());
    match service
        .fuse_incidents(&req.primary_incident_id, req.sources, &tenant_id)
        .await
    {
        Ok(fused) => Ok(Json(fused)),
        Err(e) => {
            error!("Failed to fuse incidents: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/correlation/review
pub async fn review_fusion_proposal(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<SubmitFusionReviewRequest>,
) -> Result<Json<SignalCorrelation>, (StatusCode, String)> {
    let service = CorrelationService::new(Arc::new(pool));
    match service.review_fusion_proposal(req).await {
        Ok(corr) => Ok(Json(corr)),
        Err(e) => {
            error!("Failed to review fusion proposal: {}", e);
            Err((StatusCode::BAD_REQUEST, e))
        }
    }
}

/// GET /api/v1/correlation/clusters
pub async fn list_event_clusters(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<EventCluster>>, (StatusCode, String)> {
    let service = CorrelationService::new(Arc::new(pool));
    match service.detect_event_clusters("default_org").await {
        Ok(clusters) => Ok(Json(clusters)),
        Err(e) => {
            error!("Failed to list event clusters: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/correlation/clusters/:id/hypothesis
pub async fn propose_root_cause(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
) -> Result<Json<RootCauseHypothesis>, (StatusCode, String)> {
    let service = CorrelationService::new(Arc::new(pool));
    match service.propose_root_cause_hypothesis(&id).await {
        Ok(hypo) => Ok(Json(hypo)),
        Err(e) => {
            error!("Failed to propose root cause hypothesis: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/correlation/timeline/:incident_id
pub async fn get_correlation_timeline(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(incident_id): Path<String>,
) -> Result<Json<Vec<CorrelationTimelineStep>>, (StatusCode, String)> {
    let service = CorrelationService::new(Arc::new(pool));
    match service.get_correlation_timeline(&incident_id).await {
        Ok(steps) => Ok(Json(steps)),
        Err(e) => {
            error!("Failed to get correlation timeline: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/correlation/what-if
pub async fn run_what_if_correlation(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<RunWhatIfCorrelationRequest>,
) -> Result<Json<WhatIfCorrelationResult>, (StatusCode, String)> {
    let service = CorrelationService::new(Arc::new(pool));
    match service.run_what_if_correlation(req).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to run what-if correlation: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/correlation/metrics
pub async fn get_correlation_metrics(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<CorrelationMetrics>, (StatusCode, String)> {
    let service = CorrelationService::new(Arc::new(pool));
    match service.get_correlation_metrics().await {
        Ok(metrics) => Ok(Json(metrics)),
        Err(e) => {
            error!("Failed to get correlation metrics: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}
