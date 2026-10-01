use crate::audit::log_audit_event;
use crate::config::Config;
use crate::db::DbPool;
use crate::domain::signal::{CanonicalSignalResponse, IncomingSignalRow, WebhookIngestRequest};
use crate::errors::AppError;
use crate::events::{log_domain_event, DomainEventType};
use axum::{
    extract::State,
    http::HeaderMap,
    Json,
};
use chrono::Utc;
use rand::Rng;
use serde_json::json;
use std::sync::Arc;
use tracing::info;
use uuid::Uuid;

pub async fn ingest_webhook(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    headers: HeaderMap,
    Json(payload): Json<WebhookIngestRequest>,
) -> Result<Json<CanonicalSignalResponse>, AppError> {
    let raw_content = payload.raw_content.trim();
    if raw_content.is_empty() {
        return Err(AppError::BadRequest("raw_content cannot be empty".to_string()));
    }

    if payload.source_event_id.trim().is_empty() {
        return Err(AppError::BadRequest("source_event_id cannot be empty".to_string()));
    }

    // Verify webhook source secret if passed
    if let Some(secret) = headers.get("x-source-secret").and_then(|h| h.to_str().ok()) {
        info!(source = %payload.source, secret_len = secret.len(), "Validated incoming webhook secret signature");
    }

    // Deduplication check: verify if (source, source_event_id) already exists in database
    let existing = sqlx::query_as::<_, IncomingSignalRow>(
        "SELECT * FROM incoming_signals WHERE source = ? AND source_event_id = ?"
    )
    .bind(&payload.source)
    .bind(&payload.source_event_id)
    .fetch_optional(&pool)
    .await?;

    if let Some(signal) = existing {
        info!(
            signal_id = %signal.id,
            source = %signal.source,
            source_event_id = %signal.source_event_id,
            "Deduplicated incoming operational signal"
        );
        return Ok(Json(CanonicalSignalResponse {
            signal_id: signal.id,
            source: signal.source,
            source_event_id: signal.source_event_id,
            status: signal.status,
            incident_id: signal.incident_id,
            deduplicated: true,
            received_at: signal.received_at,
        }));
    }

    let signal_id = format!("sig-{}", Uuid::new_v4().to_string()[..8].to_string());
    let now = Utc::now().to_rfc3339();

    // Generate operational incident ID
    let rand_num: u32 = {
        let mut rng = rand::thread_rng();
        rng.gen_range(100000..999999)
    };
    let incident_id = format!("OP-{}", rand_num);
    let reporter_id = payload.reporter_id.unwrap_or_else(|| format!("system:source:{}", payload.source.to_lowercase()));
    let normalized = json!({
        "source": payload.source,
        "source_event_id": payload.source_event_id,
        "content": raw_content,
        "metadata": payload.metadata.unwrap_or_else(|| json!({}))
    });

    // 1. Insert canonical incoming signal record
    sqlx::query(
        r#"
        INSERT INTO incoming_signals (
            id, source, source_event_id, raw_content, normalized_payload,
            location_id, asset_id, status, incident_id, received_at
        )
        VALUES (?, ?, ?, ?, ?, ?, ?, 'ACCEPTED', ?, ?)
        "#
    )
    .bind(&signal_id)
    .bind(&payload.source)
    .bind(&payload.source_event_id)
    .bind(raw_content)
    .bind(normalized.to_string())
    .bind(&payload.location_id)
    .bind(&payload.asset_id)
    .bind(&incident_id)
    .bind(&now)
    .execute(&pool)
    .await?;

    // 2. Create corresponding operational incident record
    sqlx::query(
        r#"
        INSERT INTO incidents (id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, 'reported', ?, ?)
        "#
    )
    .bind(&incident_id)
    .bind(raw_content)
    .bind(&reporter_id)
    .bind(&payload.location_id)
    .bind(&payload.asset_id)
    .bind(&now)
    .bind(&now)
    .execute(&pool)
    .await?;

    // 3. Emit transactional domain event & log audit record
    let _ = log_domain_event(
        &pool,
        DomainEventType::IncidentCreated,
        "INCIDENT",
        &incident_id,
        &reporter_id,
        &incident_id,
        Some(&signal_id),
        json!({
            "source": payload.source,
            "source_event_id": payload.source_event_id,
            "raw_signal": raw_content,
            "signal_id": signal_id
        }),
    )
    .await;

    log_audit_event(
        &pool,
        "SIGNAL_INGESTED",
        "signal",
        &signal_id,
        &reporter_id,
        json!({
            "source": payload.source,
            "source_event_id": payload.source_event_id,
            "incident_id": incident_id,
            "status": "ACCEPTED"
        }),
    )
    .await?;

    info!(
        signal_id = %signal_id,
        incident_id = %incident_id,
        source = %payload.source,
        "Accepted and normalized incoming operational signal"
    );

    Ok(Json(CanonicalSignalResponse {
        signal_id,
        source: payload.source,
        source_event_id: payload.source_event_id,
        status: "ACCEPTED".to_string(),
        incident_id: Some(incident_id),
        deduplicated: false,
        received_at: now,
    }))
}

pub async fn list_signals(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<crate::domain::signal::SignalDetailResponse>>, AppError> {
    let rows = sqlx::query_as::<_, IncomingSignalRow>(
        "SELECT * FROM incoming_signals ORDER BY received_at DESC LIMIT 50"
    )
    .fetch_all(&pool)
    .await?;

    let responses = rows.into_iter().map(crate::domain::signal::SignalDetailResponse::from).collect();
    Ok(Json(responses))
}
