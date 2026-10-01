use crate::auth::AuthenticatedActor;
use crate::config::Config;
use crate::db::DbPool;
use crate::domain::decision_intelligence::WhatIfQuery;
use crate::errors::AppError;
use crate::workflow::decision_intelligence_service::DecisionIntelligenceService;
use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;
use std::sync::Arc;

#[derive(Debug, Deserialize)]
pub struct RoutingDecisionBody {
    pub human_decision: String, // "ACCEPTED", "MODIFIED", "REJECTED"
    pub modified_to: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct WhatIfBody {
    pub scenario_type: String,
    pub hypothetical_assignee_id: Option<String>,
    pub hypothetical_team: Option<String>,
    pub delay_minutes: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct IncidentFilter {
    pub incident_id: Option<String>,
}

/// GET /api/v1/decision/overview
pub async fn get_decision_overview(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<crate::domain::decision_intelligence::DecisionIntelligenceOverview>, AppError> {
    let overview = DecisionIntelligenceService::get_overview(&pool).await?;
    Ok(Json(overview))
}

/// GET /api/v1/decision/context/:incident_id
pub async fn get_decision_context(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(incident_id): Path<String>,
) -> Result<Json<crate::domain::decision_intelligence::DecisionContext>, AppError> {
    let ctx = DecisionIntelligenceService::assemble_decision_context(&pool, &incident_id).await?;
    Ok(Json(ctx))
}

/// GET /api/v1/decision/routing
pub async fn list_routing_recommendations(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<crate::domain::decision_intelligence::RoutingRecommendation>>, AppError> {
    let recs = DecisionIntelligenceService::list_routing_recommendations(&pool).await?;
    Ok(Json(recs))
}

/// POST /api/v1/decision/routing/:incident_id
pub async fn recommend_routing(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(incident_id): Path<String>,
) -> Result<Json<crate::domain::decision_intelligence::RoutingRecommendation>, AppError> {
    let rec = DecisionIntelligenceService::recommend_routing(&pool, &incident_id).await?;
    Ok(Json(rec))
}

/// POST /api/v1/decision/routing/:rec_id/decide
pub async fn record_routing_decision(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    actor: Option<AuthenticatedActor>,
    Path(rec_id): Path<String>,
    Json(body): Json<RoutingDecisionBody>,
) -> Result<Json<crate::domain::decision_intelligence::RoutingRecommendation>, AppError> {
    let recorded_by = actor
        .as_ref()
        .map(|a| a.user_id.as_str())
        .unwrap_or("supervisor-01");

    let rec = DecisionIntelligenceService::record_routing_decision(
        &pool,
        &rec_id,
        &body.human_decision,
        body.modified_to.as_deref(),
        recorded_by,
    )
    .await?;
    Ok(Json(rec))
}

/// POST /api/v1/decision/sla-dispatch/:incident_id
pub async fn recommend_sla_dispatch(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(incident_id): Path<String>,
) -> Result<Json<crate::domain::decision_intelligence::SlaDispatchRecommendation>, AppError> {
    let rec = DecisionIntelligenceService::recommend_sla_dispatch(&pool, &incident_id).await?;
    Ok(Json(rec))
}

/// GET /api/v1/decision/sla-dispatch
pub async fn list_sla_dispatch_recommendations(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<crate::domain::decision_intelligence::SlaDispatchRecommendation>>, AppError> {
    let recs = DecisionIntelligenceService::list_sla_dispatch_recommendations(&pool).await?;
    Ok(Json(recs))
}

/// POST /api/v1/decision/what-if/:incident_id
///
/// ANALYSIS ONLY — never mutates operational state.
pub async fn run_what_if(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    actor: Option<AuthenticatedActor>,
    Path(incident_id): Path<String>,
    Json(body): Json<WhatIfBody>,
) -> Result<Json<crate::domain::decision_intelligence::WhatIfAnalysis>, AppError> {
    let requested_by = actor
        .as_ref()
        .map(|a| a.user_id.as_str())
        .unwrap_or("supervisor-01");

    let query = WhatIfQuery {
        scenario_id: format!("wif-q-{}", chrono::Utc::now().timestamp_millis()),
        incident_id: incident_id.clone(),
        scenario_type: body.scenario_type,
        hypothetical_assignee_id: body.hypothetical_assignee_id,
        hypothetical_team: body.hypothetical_team,
        delay_minutes: body.delay_minutes,
        requested_by: requested_by.to_string(),
        requested_at: chrono::Utc::now().to_rfc3339(),
    };

    let analysis = DecisionIntelligenceService::run_what_if(&pool, query).await?;
    Ok(Json(analysis))
}

/// GET /api/v1/decision/workload
pub async fn get_workload_snapshot(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<crate::domain::decision_intelligence::WorkloadSnapshot>, AppError> {
    let overview = DecisionIntelligenceService::get_overview(&pool).await?;
    Ok(Json(overview.workload_snapshot))
}

/// GET /api/v1/decision/feedback
pub async fn list_decision_feedback(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<crate::domain::decision_intelligence::DecisionFeedback>>, AppError> {
    let feedback = DecisionIntelligenceService::list_decision_feedback(&pool).await?;
    Ok(Json(feedback))
}
