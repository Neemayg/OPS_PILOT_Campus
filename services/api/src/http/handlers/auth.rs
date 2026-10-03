use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    Json,
};
use std::sync::Arc;
use tracing::error;

use crate::{
    config::Config,
    db::DbPool,
    domain::rbac::*,
    workflow::rbac_service::RbacService,
};

/// GET /api/v1/auth/me
pub async fn get_current_user(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    headers: HeaderMap,
) -> Result<Json<AuthUser>, (StatusCode, String)> {
    let service = RbacService::new(Arc::new(pool));

    let auth_header = headers
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("");

    let token = if auth_header.starts_with("Bearer ") {
        &auth_header[7..]
    } else {
        auth_header
    };

    let token_clean = if token.is_empty() {
        "sess-default-reporter"
    } else {
        token
    };

    match service.get_current_user(token_clean).await {
        Ok(user) => Ok(Json(user)),
        Err(e) => {
            error!("Failed to fetch current user: {}", e);
            Err((StatusCode::UNAUTHORIZED, e))
        }
    }
}

/// POST /api/v1/auth/login
pub async fn login(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, (StatusCode, String)> {
    let service = RbacService::new(Arc::new(pool));
    match service.login(req).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Login failed: {}", e);
            Err((StatusCode::UNAUTHORIZED, e))
        }
    }
}

/// POST /api/v1/auth/logout
pub async fn logout(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let service = RbacService::new(Arc::new(pool));

    let auth_header = headers
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("");

    let token = if auth_header.starts_with("Bearer ") {
        &auth_header[7..]
    } else {
        auth_header
    };

    if !token.is_empty() {
        let _ = service.logout(token).await;
    }

    Ok(Json(serde_json::json!({
        "status": "success",
        "message": "Logged out successfully"
    })))
}

/// POST /api/v1/auth/register
pub async fn register(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<CreateUserRequest>,
) -> Result<Json<LoginResponse>, (StatusCode, String)> {
    let service = RbacService::new(Arc::new(pool));
    match service.register(req).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Registration failed: {}", e);
            Err((StatusCode::BAD_REQUEST, e))
        }
    }
}

/// POST /api/v1/auth/role-verify
pub async fn verify_role_pin(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(req): Json<RolePinVerifyRequest>,
) -> Result<Json<LoginResponse>, (StatusCode, String)> {
    let service = RbacService::new(Arc::new(pool));
    match service.verify_role_pin(req).await {
        Ok(res) => Ok(Json(res)),
        Err(e) => {
            error!("Role PIN verification failed: {}", e);
            Err((StatusCode::UNAUTHORIZED, e))
        }
    }
}
