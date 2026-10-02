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
    domain::orchestration::*,
    workflow::orchestration_service::OrchestrationService,
};

#[derive(Debug, Deserialize)]
pub struct ProposePlanBody {
    pub incident_id: String,
    pub cluster_id: Option<String>,
    pub strategy: Option<String>,
    pub tenant_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct WhatIfPlanBody {
    pub incident_id: String,
}

/// GET /api/v1/orchestration/overview
pub async fn get_orchestration_overview(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<OrchestrationOverviewResponse>, (StatusCode, String)> {
    let service = OrchestrationService::new(Arc::new(pool));
    match service.get_orchestration_overview("default_org").await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to get orchestration overview: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/orchestration/plans/propose
pub async fn propose_plan(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<ProposePlanBody>,
) -> Result<Json<ResolutionPlan>, (StatusCode, String)> {
    let service = OrchestrationService::new(Arc::new(pool));
    let tenant_id = req.tenant_id.unwrap_or_else(|| "default_org".to_string());
    let strat = match req.strategy.as_deref() {
        Some("FASTEST_SAFE_RESOLUTION") => ResolutionStrategy::FastestSafeResolution,
        Some("MINIMUM_DISRUPTION") => ResolutionStrategy::MinimumDisruption,
        Some("SLA_FIRST") => ResolutionStrategy::SlaFirst,
        _ => ResolutionStrategy::PreventiveResolution,
    };

    match service
        .propose_resolution_plan(&req.incident_id, req.cluster_id.as_deref(), strat, &tenant_id)
        .await
    {
        Ok(plan) => Ok(Json(plan)),
        Err(e) => {
            error!("Failed to propose plan: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/orchestration/plans/review
pub async fn review_plan(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<ReviewPlanRequest>,
) -> Result<Json<ResolutionPlan>, (StatusCode, String)> {
    let service = OrchestrationService::new(Arc::new(pool));
    match service.review_resolution_plan(req).await {
        Ok(plan) => Ok(Json(plan)),
        Err(e) => {
            error!("Failed to review plan: {}", e);
            Err((StatusCode::BAD_REQUEST, e))
        }
    }
}

/// POST /api/v1/orchestration/plans/:id/execute
pub async fn execute_plan(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
) -> Result<Json<WorkPackage>, (StatusCode, String)> {
    let service = OrchestrationService::new(Arc::new(pool));
    match service.execute_resolution_plan(&id).await {
        Ok(wp) => Ok(Json(wp)),
        Err(e) => {
            error!("Failed to execute plan: {}", e);
            Err((StatusCode::BAD_REQUEST, e))
        }
    }
}

/// GET /api/v1/orchestration/work-packages
pub async fn list_work_packages(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<WorkPackage>>, (StatusCode, String)> {
    let service = OrchestrationService::new(Arc::new(pool));
    match service.list_active_work_packages("default_org").await {
        Ok(packages) => Ok(Json(packages)),
        Err(e) => {
            error!("Failed to list work packages: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/orchestration/what-if-plan
pub async fn run_what_if_plan(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<WhatIfPlanBody>,
) -> Result<Json<WhatIfPlanComparisonResult>, (StatusCode, String)> {
    let service = OrchestrationService::new(Arc::new(pool));
    match service.run_what_if_resolution_plan(&req.incident_id).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to run what-if plan: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}
