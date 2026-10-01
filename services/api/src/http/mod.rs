pub mod handlers;

use crate::config::Config;
use crate::db::DbPool;
use axum::{
    routing::{get, post},
    Extension, Router,
};
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

pub fn create_router(pool: DbPool, config: Arc<Config>) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let state = (pool, config.clone());

    Router::new()
        .route("/health", get(handlers::health::health_check))
        .route("/api/v1/health", get(handlers::health::health_check))
        .route("/api/v1/readiness", get(handlers::health::readiness_check))
        .route("/api/v1/organizations", get(handlers::organization::list_organizations))
        .route(
            "/api/v1/ingest/webhook",
            post(handlers::ingest::ingest_webhook),
        )
        .route(
            "/api/v1/ingest/email",
            post(handlers::ingest::ingest_email),
        )
        .route(
            "/api/v1/ingest/whatsapp",
            get(handlers::ingest::verify_whatsapp_webhook).post(handlers::ingest::ingest_whatsapp_webhook),
        )
        .route(
            "/api/v1/ingest/signals",
            get(handlers::ingest::list_signals),
        )
        .route(
            "/api/v1/metrics/intake",
            get(handlers::ingest::get_intake_metrics),
        )
        .route(
            "/api/v1/incidents",
            post(handlers::incidents::create_incident).get(handlers::incidents::list_incidents),
        )
        .route(
            "/api/v1/incidents/:id",
            get(handlers::incidents::get_incident),
        )
        .route(
            "/api/v1/incidents/:id/understand",
            post(handlers::understanding::understand_incident)
                .get(handlers::understanding::get_understanding),
        )
        .route(
            "/api/v1/incidents/:id/context",
            post(handlers::context::build_context).get(handlers::context::get_context),
        )
        .route(
            "/api/v1/incidents/:id/decision",
            post(handlers::decision::evaluate_decision).get(handlers::decision::get_decision),
        )
        .route(
            "/api/v1/incidents/:id/policy-evaluation",
            post(handlers::policy::evaluate_policy).get(handlers::policy::get_policy_evaluation),
        )
        .route(
            "/api/v1/incidents/:id/task",
            post(handlers::task::create_task),
        )
        .route("/api/v1/tasks", get(handlers::task::list_tasks))
        .route("/api/v1/tasks/:id", get(handlers::task::get_task))
        .route(
            "/api/v1/tasks/:id/approve",
            post(handlers::task::approve_task),
        )
        .route(
            "/api/v1/tasks/:id/assign",
            post(handlers::task::assign_task),
        )
        .route("/api/v1/tasks/:id/start", post(handlers::task::start_task))
        .route(
            "/api/v1/tasks/:id/complete",
            post(handlers::task::complete_task),
        )
        .route(
            "/api/v1/tasks/:id/evidence",
            post(handlers::evidence::upload_evidence).get(handlers::evidence::list_task_evidence),
        )
        .route(
            "/api/v1/evidence/:id",
            get(handlers::evidence::get_evidence),
        )
        .route(
            "/api/v1/tasks/:id/verification",
            post(handlers::verification::evaluate_verification)
                .get(handlers::verification::evaluate_verification),
        )
        .route(
            "/api/v1/tasks/:id/verify",
            post(handlers::verification::verify_task_approval),
        )
        .route(
            "/api/v1/tasks/:id/rework",
            post(handlers::verification::request_rework),
        )
        .route(
            "/api/v1/incidents/:id/replay",
            get(handlers::memory::get_incident_replay),
        )
        .route(
            "/api/v1/incidents/:id/outcome",
            get(handlers::memory::get_incident_outcome),
        )
        .route(
            "/api/v1/tasks/:id/outcome",
            get(handlers::memory::get_task_outcome),
        )
        .route(
            "/api/v1/metrics/operations",
            get(handlers::metrics::get_operations_metrics),
        )
        .route(
            "/api/v1/memory/asset/:id",
            get(handlers::memory::get_asset_history),
        )
        .route(
            "/api/v1/memory/location/:id",
            get(handlers::memory::get_location_history),
        )
        .route(
            "/api/v1/memory/technician/:id",
            get(handlers::memory::get_technician_history),
        )
        .route(
            "/api/v1/memory/recurrence/:incident_id",
            get(handlers::memory::get_recurrence_info),
        )
        .route(
            "/api/v1/predictive/command-center",
            get(handlers::predictive::get_command_center_overview),
        )
        .route(
            "/api/v1/predictive/recurrence",
            get(handlers::predictive::get_recurrence_patterns),
        )
        .route(
            "/api/v1/predictive/asset-risk",
            get(handlers::predictive::get_asset_risk_signals),
        )
        .route(
            "/api/v1/predictive/hotspots",
            get(handlers::predictive::get_operational_hotspots),
        )
        .route(
            "/api/v1/predictive/sla-risk",
            get(handlers::predictive::get_sla_risk_alerts),
        )
        .route(
            "/api/v1/predictive/workload",
            get(handlers::predictive::get_workload_context),
        )
        .route(
            "/api/v1/predictive/recommendations",
            get(handlers::predictive::get_proactive_recommendations),
        )
        .route(
            "/api/v1/predictive/recommendations/:id/accept",
            post(handlers::predictive::accept_recommendation),
        )
        .route(
            "/api/v1/predictive/recommendations/:id/dismiss",
            post(handlers::predictive::dismiss_recommendation),
        )
        .route(
            "/api/v1/predictive/evaluation",
            get(handlers::predictive::get_predictive_evaluation),
        )
        .route(
            "/api/v1/automation/overview",
            get(handlers::automation::get_automation_overview),
        )
        .route(
            "/api/v1/automation/rules",
            get(handlers::automation::get_automation_rules),
        )
        .route(
            "/api/v1/automation/executions",
            get(handlers::automation::get_automation_executions),
        )
        .route(
            "/api/v1/automation/execute",
            post(handlers::automation::execute_recommendation),
        )
        .route(
            "/api/v1/automation/executions/:id/approve",
            post(handlers::automation::approve_execution),
        )
        .route(
            "/api/v1/automation/executions/:id/dismiss",
            post(handlers::automation::dismiss_execution),
        )
        .route(
            "/api/v1/automation/memory",
            get(handlers::automation::get_institutional_memories),
        )
        .route("/api/v1/users", get(handlers::user::list_users))
        .route("/api/v1/users/:id", get(handlers::user::get_user))
        .route("/api/v1/stream", get(handlers::stream::stream_events))
        .route("/api/v1/demo/reset", post(handlers::demo::reset_demo_data))
        // Phase 18 — Decision Intelligence & Operational Optimization
        .route(
            "/api/v1/decision/overview",
            get(handlers::decision_intelligence::get_decision_overview),
        )
        .route(
            "/api/v1/decision/context/:incident_id",
            get(handlers::decision_intelligence::get_decision_context),
        )
        .route(
            "/api/v1/decision/routing",
            get(handlers::decision_intelligence::list_routing_recommendations),
        )
        .route(
            "/api/v1/decision/routing/:incident_id",
            post(handlers::decision_intelligence::recommend_routing),
        )
        .route(
            "/api/v1/decision/routing/:rec_id/decide",
            post(handlers::decision_intelligence::record_routing_decision),
        )
        .route(
            "/api/v1/decision/sla-dispatch/:incident_id",
            post(handlers::decision_intelligence::recommend_sla_dispatch),
        )
        .route(
            "/api/v1/decision/sla-dispatch",
            get(handlers::decision_intelligence::list_sla_dispatch_recommendations),
        )
        .route(
            "/api/v1/decision/what-if/:incident_id",
            post(handlers::decision_intelligence::run_what_if),
        )
        .route(
            "/api/v1/decision/workload",
            get(handlers::decision_intelligence::get_workload_snapshot),
        )
        .route(
            "/api/v1/decision/feedback",
            get(handlers::decision_intelligence::list_decision_feedback),
        )
        .layer(Extension(config))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
