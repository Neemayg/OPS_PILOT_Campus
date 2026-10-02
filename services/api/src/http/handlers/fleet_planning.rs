use axum::{
    extract::State,
    http::StatusCode,
    Json,
};
use std::sync::Arc;
use tracing::error;

use crate::{
    config::Config,
    db::DbPool,
    domain::fleet_planning::*,
    workflow::fleet_planning_service::FleetPlanningService,
};

/// GET /api/v1/fleet-planning/overview
pub async fn get_preventive_planning_overview(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<PreventivePlanningOverviewResponse>, (StatusCode, String)> {
    let service = FleetPlanningService::new(Arc::new(pool));
    match service.get_preventive_planning_overview("default_org").await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to get planning overview: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/fleet-planning/portfolio
pub async fn get_fleet_portfolio(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<FleetPortfolioView>, (StatusCode, String)> {
    let service = FleetPlanningService::new(Arc::new(pool));
    match service.get_fleet_portfolio("default_org").await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to get fleet portfolio: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/fleet-planning/queue
pub async fn get_maintenance_priority_queue(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<MaintenanceQueueItem>>, (StatusCode, String)> {
    let service = FleetPlanningService::new(Arc::new(pool));
    match service.get_maintenance_priority_queue("default_org").await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to get priority queue: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/fleet-planning/location-batches
pub async fn get_location_batch_opportunities(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<LocationBatchOpportunity>>, (StatusCode, String)> {
    let service = FleetPlanningService::new(Arc::new(pool));
    match service.get_location_batch_opportunities("default_org").await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to get location batch opportunities: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

#[derive(serde::Deserialize)]
pub struct ProposePlanInput {
    pub strategy: Option<String>,
}

/// POST /api/v1/fleet-planning/plans/propose
pub async fn propose_maintenance_plan(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(input): Json<ProposePlanInput>,
) -> Result<Json<MaintenancePlan>, (StatusCode, String)> {
    let service = FleetPlanningService::new(Arc::new(pool));
    match service.propose_maintenance_plan("default_org", input.strategy).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to propose maintenance plan: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/fleet-planning/plans/review
pub async fn review_maintenance_plan(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<ReviewPlanRequest>,
) -> Result<Json<MaintenancePlan>, (StatusCode, String)> {
    let service = FleetPlanningService::new(Arc::new(pool));
    match service.review_maintenance_plan(req).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to review maintenance plan: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/fleet-planning/what-if
pub async fn run_plan_what_if_simulation(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<PlanWhatIfSimulationResult>, (StatusCode, String)> {
    let service = FleetPlanningService::new(Arc::new(pool));
    match service.run_plan_what_if_simulation("default_org").await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to run plan what-if simulation: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}
