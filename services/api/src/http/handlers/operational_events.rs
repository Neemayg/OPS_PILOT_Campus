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
    domain::operational_events::*,
    workflow::operational_event_service::OperationalEventService,
};

/// GET /api/v1/operational-events/:entity_id/timeline
pub async fn get_entity_timeline(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(entity_id): Path<String>,
) -> Result<Json<Vec<OperationalEvent>>, (StatusCode, String)> {
    let service = OperationalEventService::new(Arc::new(pool));
    match service.get_entity_timeline(&entity_id).await {
        Ok(events) => Ok(Json(events)),
        Err(e) => {
            error!("Failed to fetch operational timeline: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}

/// GET /api/v1/equipment/:id/status
pub async fn get_equipment_integration(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
) -> Result<Json<EquipmentIntegration>, (StatusCode, String)> {
    let service = OperationalEventService::new(Arc::new(pool));
    match service.get_equipment_integration(&id).await {
        Ok(eq) => Ok(Json(eq)),
        Err(e) => {
            error!("Failed to fetch equipment integration: {}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, e))
        }
    }
}
