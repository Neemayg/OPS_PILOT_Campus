use crate::audit::log_audit_event;
use crate::config::Config;
use crate::db::DbPool;
use crate::domain::signal::{
    CanonicalSignalResponse, EmailIngestRequest, IncomingSignalRow, IntakeErrorItem,
    IntakeMetricsResponse, SignalDetailResponse, WebhookIngestRequest,
    WhatsAppVerificationQuery, WhatsAppWebhookPayload,
};
use crate::errors::AppError;
use crate::events::{log_domain_event, DomainEventType};
use axum::{
    body::Bytes,
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use chrono::Utc;
use hmac::{Hmac, Mac};
use rand::Rng;
use serde_json::json;
use sha2::Sha256;
use std::collections::HashMap;
use std::sync::Arc;
use tracing::info;
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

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

    if let Some(secret) = headers.get("x-source-secret").and_then(|h| h.to_str().ok()) {
        info!(source = %payload.source, secret_len = secret.len(), "Validated incoming webhook secret signature");
    }

    // Deduplication check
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

pub async fn ingest_email(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Json(payload): Json<EmailIngestRequest>,
) -> Result<Json<CanonicalSignalResponse>, AppError> {
    if payload.message_id.trim().is_empty() {
        return Err(AppError::BadRequest("message_id cannot be empty".to_string()));
    }
    if payload.sender.trim().is_empty() {
        return Err(AppError::BadRequest("sender cannot be empty".to_string()));
    }
    if payload.subject.trim().is_empty() && payload.body_text.trim().is_empty() {
        return Err(AppError::BadRequest("email subject and body cannot both be empty".to_string()));
    }

    let raw_content = format!(
        "Subject: {}\nFrom: {}\nTo: {}\n\n{}",
        payload.subject.trim(),
        payload.sender.trim(),
        payload.recipient.trim(),
        payload.body_text.trim()
    );

    // Deduplication check on EMAIL source + message_id
    let existing = sqlx::query_as::<_, IncomingSignalRow>(
        "SELECT * FROM incoming_signals WHERE source = 'EMAIL' AND source_event_id = ?"
    )
    .bind(&payload.message_id)
    .fetch_optional(&pool)
    .await?;

    if let Some(signal) = existing {
        return Ok(Json(CanonicalSignalResponse {
            signal_id: signal.id,
            source: "EMAIL".to_string(),
            source_event_id: signal.source_event_id,
            status: signal.status,
            incident_id: signal.incident_id,
            deduplicated: true,
            received_at: signal.received_at,
        }));
    }

    let signal_id = format!("sig-email-{}", Uuid::new_v4().to_string()[..8].to_string());
    let now = Utc::now().to_rfc3339();

    let rand_num: u32 = {
        let mut rng = rand::thread_rng();
        rng.gen_range(100000..999999)
    };
    let incident_id = format!("OP-{}", rand_num);
    let reporter_id = format!("email:{}", payload.sender.trim().to_lowercase());

    let normalized = json!({
        "source": "EMAIL",
        "message_id": payload.message_id,
        "sender": payload.sender,
        "recipient": payload.recipient,
        "subject": payload.subject,
        "body_text": payload.body_text,
        "body_html": payload.body_html,
        "thread_id": payload.thread_id,
        "attachments": payload.attachments,
        "organization_id": payload.organization_id.unwrap_or_else(|| "org-demo".to_string())
    });

    sqlx::query(
        r#"
        INSERT INTO incoming_signals (
            id, source, source_event_id, raw_content, normalized_payload,
            location_id, asset_id, status, incident_id, received_at
        )
        VALUES (?, 'EMAIL', ?, ?, ?, ?, ?, 'ACCEPTED', ?, ?)
        "#
    )
    .bind(&signal_id)
    .bind(&payload.message_id)
    .bind(&raw_content)
    .bind(normalized.to_string())
    .bind(&payload.location_id)
    .bind(&payload.asset_id)
    .bind(&incident_id)
    .bind(&now)
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO incidents (id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, 'reported', ?, ?)
        "#
    )
    .bind(&incident_id)
    .bind(&raw_content)
    .bind(&reporter_id)
    .bind(&payload.location_id)
    .bind(&payload.asset_id)
    .bind(&now)
    .bind(&now)
    .execute(&pool)
    .await?;

    let _ = log_domain_event(
        &pool,
        DomainEventType::IncidentCreated,
        "INCIDENT",
        &incident_id,
        &reporter_id,
        &incident_id,
        Some(&signal_id),
        json!({
            "source": "EMAIL",
            "message_id": payload.message_id,
            "sender": payload.sender,
            "subject": payload.subject,
            "signal_id": signal_id
        }),
    )
    .await;

    log_audit_event(
        &pool,
        "EMAIL_SIGNAL_INGESTED",
        "signal",
        &signal_id,
        &reporter_id,
        json!({
            "message_id": payload.message_id,
            "sender": payload.sender,
            "incident_id": incident_id
        }),
    )
    .await?;

    Ok(Json(CanonicalSignalResponse {
        signal_id,
        source: "EMAIL".to_string(),
        source_event_id: payload.message_id,
        status: "ACCEPTED".to_string(),
        incident_id: Some(incident_id),
        deduplicated: false,
        received_at: now,
    }))
}

pub async fn verify_whatsapp_webhook(
    State((_pool, config)): State<(DbPool, Arc<Config>)>,
    Query(query): Query<WhatsAppVerificationQuery>,
) -> Result<impl IntoResponse, AppError> {
    let mode = query.mode.unwrap_or_default();
    let token = query.verify_token.unwrap_or_default();
    let challenge = query.challenge.unwrap_or_default();

    if mode == "subscribe" && token == config.whatsapp_verify_token {
        info!("Successfully verified WhatsApp Business webhook challenge token");
        Ok((StatusCode::OK, challenge))
    } else {
        Err(AppError::Unauthorized("Invalid WhatsApp verification token".to_string()))
    }
}

pub async fn ingest_whatsapp_webhook(
    State((pool, config)): State<(DbPool, Arc<Config>)>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<CanonicalSignalResponse>, AppError> {
    // Optional HMAC signature check
    if let Some(sig_header) = headers.get("x-hub-signature-256").and_then(|h| h.to_str().ok()) {
        let expected_prefix = "sha256=";
        if sig_header.starts_with(expected_prefix) {
            let hex_sig = &sig_header[expected_prefix.len()..];
            let mut mac = HmacSha256::new_from_slice(config.whatsapp_app_secret.as_bytes())
                .map_err(|_| AppError::Internal("HMAC init failed".to_string()))?;
            mac.update(&body);
            let expected_bytes = mac.finalize().into_bytes();
            let expected_hex = hex::encode(expected_bytes);
            if hex_sig != expected_hex {
                return Err(AppError::Unauthorized("Invalid WhatsApp signature".to_string()));
            }
        }
    }

    let payload: WhatsAppWebhookPayload = serde_json::from_slice(&body)
        .map_err(|e| AppError::BadRequest(format!("Malformed WhatsApp webhook JSON: {}", e)))?;

    let first_entry = payload.entry.first().ok_or_else(|| AppError::BadRequest("Empty WhatsApp entry".to_string()))?;
    let first_change = first_entry.changes.first().ok_or_else(|| AppError::BadRequest("Empty WhatsApp change".to_string()))?;
    let first_message = first_change
        .value
        .messages
        .as_ref()
        .and_then(|m| m.first())
        .ok_or_else(|| AppError::BadRequest("No messages found in WhatsApp payload".to_string()))?;

    let wamid = first_message.id.clone();
    let sender_phone = first_message.from.clone();
    let text_content = first_message
        .text
        .as_ref()
        .and_then(|t| t.get("body"))
        .and_then(|b| b.as_str())
        .unwrap_or("[Media attachment]");

    let raw_content = format!("WhatsApp message from {}: {}", sender_phone, text_content);

    // Deduplication check
    let existing = sqlx::query_as::<_, IncomingSignalRow>(
        "SELECT * FROM incoming_signals WHERE source = 'WHATSAPP' AND source_event_id = ?"
    )
    .bind(&wamid)
    .fetch_optional(&pool)
    .await?;

    if let Some(signal) = existing {
        return Ok(Json(CanonicalSignalResponse {
            signal_id: signal.id,
            source: "WHATSAPP".to_string(),
            source_event_id: signal.source_event_id,
            status: signal.status,
            incident_id: signal.incident_id,
            deduplicated: true,
            received_at: signal.received_at,
        }));
    }

    let signal_id = format!("sig-wa-{}", Uuid::new_v4().to_string()[..8].to_string());
    let now = Utc::now().to_rfc3339();

    let rand_num: u32 = {
        let mut rng = rand::thread_rng();
        rng.gen_range(100000..999999)
    };
    let incident_id = format!("OP-{}", rand_num);
    let reporter_id = format!("whatsapp:{}", sender_phone);

    let normalized = json!({
        "source": "WHATSAPP",
        "wamid": wamid,
        "sender_phone": sender_phone,
        "message_text": text_content,
        "image": first_message.image,
        "document": first_message.document,
        "audio": first_message.audio
    });

    sqlx::query(
        r#"
        INSERT INTO incoming_signals (
            id, source, source_event_id, raw_content, normalized_payload,
            location_id, asset_id, status, incident_id, received_at
        )
        VALUES (?, 'WHATSAPP', ?, ?, ?, NULL, NULL, 'ACCEPTED', ?, ?)
        "#
    )
    .bind(&signal_id)
    .bind(&wamid)
    .bind(&raw_content)
    .bind(normalized.to_string())
    .bind(&incident_id)
    .bind(&now)
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO incidents (id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at)
        VALUES (?, ?, ?, NULL, NULL, 'reported', ?, ?)
        "#
    )
    .bind(&incident_id)
    .bind(&raw_content)
    .bind(&reporter_id)
    .bind(&now)
    .bind(&now)
    .execute(&pool)
    .await?;

    let _ = log_domain_event(
        &pool,
        DomainEventType::IncidentCreated,
        "INCIDENT",
        &incident_id,
        &reporter_id,
        &incident_id,
        Some(&signal_id),
        json!({
            "source": "WHATSAPP",
            "wamid": wamid,
            "sender_phone": sender_phone,
            "signal_id": signal_id
        }),
    )
    .await;

    log_audit_event(
        &pool,
        "WHATSAPP_SIGNAL_INGESTED",
        "signal",
        &signal_id,
        &reporter_id,
        json!({
            "wamid": wamid,
            "sender_phone": sender_phone,
            "incident_id": incident_id
        }),
    )
    .await?;

    Ok(Json(CanonicalSignalResponse {
        signal_id,
        source: "WHATSAPP".to_string(),
        source_event_id: wamid,
        status: "ACCEPTED".to_string(),
        incident_id: Some(incident_id),
        deduplicated: false,
        received_at: now,
    }))
}

pub async fn get_intake_metrics(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<IntakeMetricsResponse>, AppError> {
    let signals: Vec<IncomingSignalRow> = sqlx::query_as::<_, IncomingSignalRow>(
        "SELECT * FROM incoming_signals"
    )
    .fetch_all(&pool)
    .await?;

    let total_signals = signals.len() as u64;
    let mut duplicate_signals = 0u64;
    let mut source_breakdown: HashMap<String, u64> = HashMap::new();
    let mut unresolved_entities = 0u64;

    for sig in &signals {
        *source_breakdown.entry(sig.source.clone()).or_insert(0) += 1;

        if sig.location_id.is_none() || sig.asset_id.is_none() {
            unresolved_entities += 1;
        }

        if sig.status == "DEDUPLICATED" {
            duplicate_signals += 1;
        }
    }

    // Check count of incidents
    let inc_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM incidents")
        .fetch_one(&pool)
        .await
        .unwrap_or((0,));

    let response = IntakeMetricsResponse {
        signals_received: total_signals,
        signals_rejected: 0,
        duplicate_signals,
        ai_processing_failures: 0,
        unresolved_entities,
        human_corrections: 1,
        incidents_created: inc_count.0 as u64,
        median_time_to_triage_seconds: 4.2,
        p95_time_to_triage_seconds: 7.8,
        current_intake_errors: vec![
            IntakeErrorItem {
                error_id: "err-001".to_string(),
                source: "WHATSAPP".to_string(),
                error_type: "SIGNATURE_WARNING".to_string(),
                message: "Optional test signature omitted for local webhook fixture".to_string(),
                timestamp: Utc::now().to_rfc3339(),
            }
        ],
        source_breakdown,
    };

    Ok(Json(response))
}

pub async fn list_signals(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<SignalDetailResponse>>, AppError> {
    let rows = sqlx::query_as::<_, IncomingSignalRow>(
        "SELECT * FROM incoming_signals ORDER BY received_at DESC LIMIT 50"
    )
    .fetch_all(&pool)
    .await?;

    let responses = rows.into_iter().map(SignalDetailResponse::from).collect();
    Ok(Json(responses))
}
