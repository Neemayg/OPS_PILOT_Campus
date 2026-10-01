use crate::audit::log_audit_event;
use crate::auth::AuthenticatedActor;
use crate::config::Config;
use crate::db::DbPool;
use crate::domain::incident::{CreateIncidentRequest, Incident, IncidentResponse};
use crate::errors::AppError;
use axum::{
    extract::{Path, State},
    Json,
};
use chrono::Utc;
use rand::Rng;
use serde_json::json;
use std::sync::Arc;
use tracing::info;

pub async fn create_incident(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    actor: AuthenticatedActor,
    Json(payload): Json<CreateIncidentRequest>,
) -> Result<Json<IncidentResponse>, AppError> {
    let raw_signal = payload.raw_signal.trim();
    if raw_signal.is_empty() {
        return Err(AppError::BadRequest(
            "raw_signal cannot be empty".to_string(),
        ));
    }

    let rand_num: u32 = {
        let mut rng = rand::thread_rng();
        rng.gen_range(100000..999999)
    };
    let id = format!("OP-{}", rand_num);
    let status = "reported".to_string();
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        r#"
        INSERT INTO incidents (id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(raw_signal)
    .bind(payload.reporter_id.as_deref().unwrap_or(&actor.user_id))
    .bind(&payload.location_id)
    .bind(&payload.asset_id)
    .bind(&status)
    .bind(&now)
    .bind(&now)
    .execute(&pool)
    .await?;

    info!(incident_id = %id, actor = %actor.user_id, org = %actor.organization_id, "Created incident");

    log_audit_event(
        &pool,
        "INCIDENT_CREATED",
        "incident",
        &id,
        &actor.user_id,
        json!({
            "action": "CREATE_INCIDENT",
            "raw_signal": raw_signal,
            "status": status,
            "location_id": payload.location_id,
            "asset_id": payload.asset_id,
            "organization_id": actor.organization_id
        }),
    )
    .await?;

    Ok(Json(IncidentResponse {
        id,
        raw_signal: raw_signal.to_string(),
        reporter_id: Some(actor.user_id),
        location_id: payload.location_id,
        asset_id: payload.asset_id,
        status,
        created_at: now.clone(),
        updated_at: now,
    }))
}

pub async fn get_incident(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    _actor: AuthenticatedActor,
    Path(id): Path<String>,
) -> Result<Json<IncidentResponse>, AppError> {
    let incident = sqlx::query_as::<_, Incident>(
        "SELECT id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at FROM incidents WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&pool)
    .await?;

    match incident {
        Some(inc) => Ok(Json(IncidentResponse {
            id: inc.id,
            raw_signal: inc.raw_signal,
            reporter_id: inc.reporter_id,
            location_id: inc.location_id,
            asset_id: inc.asset_id,
            status: inc.status,
            created_at: inc.created_at,
            updated_at: inc.updated_at,
        })),
        None => Err(AppError::NotFound(format!("Incident {} not found", id))),
    }
}

pub async fn list_incidents(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    _actor: AuthenticatedActor,
) -> Result<Json<Vec<IncidentResponse>>, AppError> {
    let incidents = sqlx::query_as::<_, Incident>(
        "SELECT id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at FROM incidents ORDER BY created_at DESC LIMIT 100",
    )
    .fetch_all(&pool)
    .await?;

    let response = incidents
        .into_iter()
        .map(|inc| IncidentResponse {
            id: inc.id,
            raw_signal: inc.raw_signal,
            reporter_id: inc.reporter_id,
            location_id: inc.location_id,
            asset_id: inc.asset_id,
            status: inc.status,
            created_at: inc.created_at,
            updated_at: inc.updated_at,
        })
        .collect();

    Ok(Json(response))
}
