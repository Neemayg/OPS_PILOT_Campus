use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use std::sync::Arc;
use tracing::error;

use crate::{
    config::Config,
    db::DbPool,
    domain::notifications::*,
    workflow::{notification_service::NotificationService, rbac_service::RbacService},
};

/// GET /api/v1/notifications
pub async fn list_notifications(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    headers: HeaderMap,
) -> Result<Json<Vec<Notification>>, (StatusCode, String)> {
    let pool_arc = Arc::new(pool);
    let rbac = RbacService::new(pool_arc.clone());
    let service = NotificationService::new(pool_arc);

    let auth_header = headers
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("");
    let token = if auth_header.starts_with("Bearer ") {
        &auth_header[7..]
    } else {
        auth_header
    };

    let user_id = match rbac.get_current_user(token).await {
        Ok(u) => u.id,
        Err(_) => "technician-dave".to_string(),
    };

    match service.list_notifications(&user_id).await {
        Ok(notifs) => Ok(Json(notifs)),
        Err(e) => {
            error!("Failed to list notifications: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/notifications/:id/read
pub async fn mark_read(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let service = NotificationService::new(Arc::new(pool));
    match service.mark_read(&id).await {
        Ok(_) => Ok(Json(serde_json::json!({ "status": "success", "id": id }))),
        Err(e) => {
            error!("Failed to mark notification read: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// POST /api/v1/notifications/read-all
pub async fn mark_all_read(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let pool_arc = Arc::new(pool);
    let rbac = RbacService::new(pool_arc.clone());
    let service = NotificationService::new(pool_arc);

    let auth_header = headers
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("");
    let token = if auth_header.starts_with("Bearer ") {
        &auth_header[7..]
    } else {
        auth_header
    };

    let user_id = match rbac.get_current_user(token).await {
        Ok(u) => u.id,
        Err(_) => "technician-dave".to_string(),
    };

    match service.mark_all_read(&user_id).await {
        Ok(_) => Ok(Json(serde_json::json!({ "status": "success" }))),
        Err(e) => {
            error!("Failed to mark all notifications read: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}
