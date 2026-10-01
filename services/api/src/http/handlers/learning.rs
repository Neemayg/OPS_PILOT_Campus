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
    domain::learning::*,
    workflow::learning_service::LearningService,
};

/// GET /api/v1/learning/overview
pub async fn get_learning_overview(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<LearningOverviewResponse>, (StatusCode, String)> {
    let service = LearningService::new(Arc::new(pool));
    match service.get_learning_overview("default_org").await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Failed to get learning overview: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/learning/feedback
pub async fn submit_feedback(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<SubmitFeedbackRequest>,
) -> Result<Json<OperationalFeedbackRecord>, (StatusCode, String)> {
    let service = LearningService::new(Arc::new(pool));
    match service.record_feedback(req).await {
        Ok(record) => Ok(Json(record)),
        Err(e) => {
            error!("Failed to submit feedback: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/learning/journey/:incident_id
pub async fn get_decision_journey(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(incident_id): Path<String>,
) -> Result<Json<DecisionJourney>, (StatusCode, String)> {
    let service = LearningService::new(Arc::new(pool));
    match service.get_decision_journey(&incident_id).await {
        Ok(journey) => Ok(Json(journey)),
        Err(e) => {
            error!("Failed to get decision journey: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/learning/quality
pub async fn list_quality_metrics(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<RecommendationQualityMetrics>>, (StatusCode, String)> {
    let service = LearningService::new(Arc::new(pool));
    match service.list_quality_metrics().await {
        Ok(metrics) => Ok(Json(metrics)),
        Err(e) => {
            error!("Failed to list quality metrics: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/learning/signals
pub async fn list_learning_signals(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<LearningSignal>>, (StatusCode, String)> {
    let service = LearningService::new(Arc::new(pool));
    match service.generate_learning_signals("default_org").await {
        Ok(signals) => Ok(Json(signals)),
        Err(e) => {
            error!("Failed to list learning signals: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/learning/proposals
pub async fn list_proposals(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<ImprovementProposal>>, (StatusCode, String)> {
    let service = LearningService::new(Arc::new(pool));
    match service.list_improvement_proposals("default_org").await {
        Ok(proposals) => Ok(Json(proposals)),
        Err(e) => {
            error!("Failed to list proposals: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/learning/proposals
pub async fn create_proposal(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<CreateProposalRequest>,
) -> Result<Json<ImprovementProposal>, (StatusCode, String)> {
    let service = LearningService::new(Arc::new(pool));
    match service.create_improvement_proposal(req).await {
        Ok(proposal) => Ok(Json(proposal)),
        Err(e) => {
            error!("Failed to create proposal: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/learning/proposals/:id/review
pub async fn review_proposal(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
    Json(req): Json<ReviewProposalRequest>,
) -> Result<Json<ImprovementProposal>, (StatusCode, String)> {
    let service = LearningService::new(Arc::new(pool));
    match service.review_improvement_proposal(&id, req).await {
        Ok(proposal) => Ok(Json(proposal)),
        Err(e) => {
            error!("Failed to review proposal: {}", e);
            Err((StatusCode::BAD_REQUEST, e))
        }
    }
}

/// GET /api/v1/learning/configurations
pub async fn list_configurations(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<VersionedConfiguration>>, (StatusCode, String)> {
    let service = LearningService::new(Arc::new(pool));
    match service.list_versioned_configurations("default_org").await {
        Ok(configs) => Ok(Json(configs)),
        Err(e) => {
            error!("Failed to list configurations: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/learning/configurations/:id/rollback
pub async fn rollback_configuration(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
) -> Result<Json<VersionedConfiguration>, (StatusCode, String)> {
    let service = LearningService::new(Arc::new(pool));
    match service.rollback_configuration(&id).await {
        Ok(cfg) => Ok(Json(cfg)),
        Err(e) => {
            error!("Failed to rollback configuration: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/learning/model-eval/run
pub async fn run_model_eval(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<ModelEvalSuite>, (StatusCode, String)> {
    let service = LearningService::new(Arc::new(pool));
    match service.run_model_eval_suite("gemini-1.5-pro", "v1.4").await {
        Ok(suite) => Ok(Json(suite)),
        Err(e) => {
            error!("Failed to run model eval: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/learning/experiments
pub async fn list_experiments(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<DecisionExperiment>>, (StatusCode, String)> {
    let service = LearningService::new(Arc::new(pool));
    match service.list_experiments("default_org").await {
        Ok(exps) => Ok(Json(exps)),
        Err(e) => {
            error!("Failed to list experiments: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/learning/experiments
pub async fn create_experiment(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<CreateExperimentRequest>,
) -> Result<Json<DecisionExperiment>, (StatusCode, String)> {
    let service = LearningService::new(Arc::new(pool));
    match service.create_experiment(req).await {
        Ok(exp) => Ok(Json(exp)),
        Err(e) => {
            error!("Failed to create experiment: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/learning/offline-sync
pub async fn sync_offline_feedback(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<SyncOfflineFeedbackRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let service = LearningService::new(Arc::new(pool));
    match service.sync_offline_feedback(req).await {
        Ok(count) => Ok(Json(serde_json::json!({
            "status": "SYNCED",
            "synced_count": count
        }))),
        Err(e) => {
            error!("Failed to sync offline feedback: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}
