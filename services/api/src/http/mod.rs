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
        .route(
            "/api/v1/incidents",
            post(handlers::incidents::create_incident)
                .get(handlers::incidents::list_incidents),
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
            post(handlers::context::build_context)
                .get(handlers::context::get_context),
        )
        .route(
            "/api/v1/incidents/:id/decision",
            post(handlers::decision::evaluate_decision)
                .get(handlers::decision::get_decision),
        )
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
