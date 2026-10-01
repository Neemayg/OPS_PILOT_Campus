pub mod handlers;

use crate::config::Config;
use crate::db::DbPool;
use axum::{
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

pub fn create_router(pool: DbPool, config: Arc<Config>) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let state = (pool, config);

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
            "/api/v1/ingest/signals",
            get(handlers::ingest::list_signals),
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
        .route("/api/v1/users", get(handlers::user::list_users))
        .route("/api/v1/users/:id", get(handlers::user::get_user))
        .route("/api/v1/stream", get(handlers::stream::stream_events))
        .route("/api/v1/demo/reset", post(handlers::demo::reset_demo_data))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
