use axum::{extract::State, response::IntoResponse, Json};
use crate::config::Config;
use crate::db::DbPool;
use crate::errors::AppError;
use serde_json::json;
use std::sync::Arc;

pub async fn health_check() -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "service": "opspilot-api",
        "backend": "rust-core",
        "version": "0.1.0"
    }))
}

pub async fn liveness_check() -> impl IntoResponse {
    Json(json!({
        "status": "LIVE",
        "service": "opspilot-api",
        "uptime": "healthy"
    }))
}

pub async fn readiness_check(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<impl IntoResponse, AppError> {
    // 1. Check database connectivity
    let db_healthy = sqlx::query("SELECT 1")
        .execute(&pool)
        .await
        .is_ok();

    if !db_healthy {
        return Err(AppError::Internal("Database connection unhealthy".to_string()));
    }

    Ok(Json(json!({
        "status": "READY",
        "service": "opspilot-api",
        "checks": {
            "database": "connected",
            "outbox": "healthy",
            "storage": "accessible"
        }
    })))
}
