use crate::config::Config;
use crate::db::DbPool;
use crate::domain::evidence::EvidenceResponse;
use crate::errors::AppError;
use crate::workflow::verification_service::VerificationWorkflowService;
use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

#[derive(Deserialize)]
pub struct EvidenceUploadRequest {
    pub evidence_type: String,
    #[serde(alias = "file_name")]
    pub filename: Option<String>,
    pub mime_type: Option<String>,
    pub content_base64: Option<String>,
    #[serde(alias = "notes")]
    pub note_text: Option<String>,
    pub metadata: Option<serde_json::Value>,
}

async fn resolve_actor_info(
    pool: &DbPool,
    config: &Config,
    headers: &HeaderMap,
) -> Result<(String, String), AppError> {
    crate::auth::resolve_request_actor(pool, config, headers, "tech-hvac-01").await
}

pub async fn upload_evidence(
    State((pool, config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<EvidenceUploadRequest>,
) -> Result<Json<EvidenceResponse>, AppError> {
    let (actor_id, _) = resolve_actor_info(&pool, &config, &headers).await?;

    let (file_bytes, filename, default_mime) = if let Some(b64) = &payload.content_base64 {
        let bytes = base64_decode(b64)?;
        let fname = payload
            .filename
            .unwrap_or_else(|| "evidence.jpg".to_string());
        let mime = "image/jpeg".to_string();
        (bytes, fname, mime)
    } else if let Some(txt) = &payload.note_text {
        let bytes = txt.as_bytes().to_vec();
        let fname = payload.filename.unwrap_or_else(|| "note.txt".to_string());
        let mime = "text/plain".to_string();
        (bytes, fname, mime)
    } else if let Some(meta) = &payload.metadata {
        let bytes = serde_json::to_vec(meta).unwrap_or_default();
        let fname = payload
            .filename
            .unwrap_or_else(|| "checklist.json".to_string());
        let mime = "application/json".to_string();
        (bytes, fname, mime)
    } else {
        let bytes = b"Evidence submitted".to_vec();
        let fname = payload
            .filename
            .unwrap_or_else(|| "evidence.bin".to_string());
        let mime = "text/plain".to_string();
        (bytes, fname, mime)
    };

    let mime_type = payload.mime_type.unwrap_or(default_mime);

    let mut metadata_val = payload.metadata.unwrap_or_else(|| json!({}));
    // Keep the technician's note readable for reviewers and reporters.
    if let (Some(txt), Some(obj)) = (payload.note_text.as_ref(), metadata_val.as_object_mut()) {
        obj.entry("note_text").or_insert_with(|| json!(txt));
    }

    let resp = VerificationWorkflowService::upload_evidence(
        &pool,
        &config,
        &task_id,
        &actor_id,
        &payload.evidence_type,
        &filename,
        &mime_type,
        &file_bytes,
        metadata_val,
    )
    .await?;

    Ok(Json(resp))
}

pub async fn get_evidence(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(evidence_id): Path<String>,
) -> Result<Json<EvidenceResponse>, AppError> {
    let resp = VerificationWorkflowService::get_evidence_by_id(&pool, &evidence_id).await?;
    Ok(Json(resp))
}

pub async fn list_task_evidence(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(task_id): Path<String>,
) -> Result<Json<Vec<EvidenceResponse>>, AppError> {
    let resp = VerificationWorkflowService::list_evidence_for_task(&pool, &task_id).await?;
    Ok(Json(resp))
}

fn base64_decode(input: &str) -> Result<Vec<u8>, AppError> {
    // Simple base64 decoding helper or standard byte decoding
    use base64::Engine;
    base64::engine::general_purpose::STANDARD
        .decode(input.trim())
        .map_err(|e| AppError::BadRequest(format!("Invalid base64 payload: {}", e)))
}
