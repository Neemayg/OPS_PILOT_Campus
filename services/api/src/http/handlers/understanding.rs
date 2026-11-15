use crate::ai::gemini::GeminiClient;
use crate::audit::log_audit_event;
use crate::config::Config;
use crate::db::DbPool;
use crate::domain::incident::Incident;
use crate::domain::understanding::{
    CandidateEntity, IncidentUnderstandingResponse, IncidentUnderstandingRow,
};
use crate::errors::AppError;
use axum::{
    extract::{Path, State},
    Json,
};
use chrono::Utc;
use serde_json::json;
use std::sync::Arc;
use uuid::Uuid;

pub async fn understand_incident(
    State((pool, config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
) -> Result<Json<IncidentUnderstandingResponse>, AppError> {
    let incident = sqlx::query_as::<_, Incident>(
        "SELECT id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at FROM incidents WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&pool)
    .await?;

    let incident = match incident {
        Some(inc) => inc,
        None => return Err(AppError::NotFound(format!("Incident {} not found", id))),
    };

    let gemini_client = GeminiClient::new(&config);
    let (payload, project_id, provider) = gemini_client
        .analyze_incident_with_provider(&incident.raw_signal)
        .await?;

    let und_id = format!("und-{}", Uuid::new_v4().to_string()[..8].to_string());
    let now = Utc::now().to_rfc3339();

    let loc_json =
        serde_json::to_string(&payload.location_candidate).unwrap_or_else(|_| "{}".to_string());
    let ast_json =
        serde_json::to_string(&payload.asset_candidate).unwrap_or_else(|_| "{}".to_string());
    let payload_json = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string());

    sqlx::query(
        r#"
        INSERT INTO incident_understandings (
            id, incident_id, model_provider, model_version, project_id, prompt_version,
            summary, language, category_candidate, issue_candidate, location_candidate,
            asset_candidate, structured_payload, confidence, created_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&und_id)
    .bind(&id)
    .bind(provider)
    .bind(&config.gemini_model)
    .bind(&project_id)
    .bind("v1.0")
    .bind(&payload.summary)
    .bind(&payload.detected_language)
    .bind(&payload.category_candidate)
    .bind(&payload.issue_candidate)
    .bind(&loc_json)
    .bind(&ast_json)
    .bind(&payload_json)
    .bind(payload.understanding_confidence)
    .bind(&now)
    .execute(&pool)
    .await?;

    log_audit_event(
        &pool,
        "INCIDENT_UNDERSTOOD",
        "incident",
        &id,
        "system:gemini_engine",
        json!({
            "action": "UNDERSTAND_INCIDENT",
            "understanding_id": und_id,
            "project_id": project_id,
            "model_provider": provider,
            "category_candidate": payload.category_candidate,
            "confidence": payload.understanding_confidence,
        }),
    )
    .await?;

    let payload_val = serde_json::to_value(&payload).unwrap_or_default();

    Ok(Json(IncidentUnderstandingResponse {
        id: und_id,
        incident_id: id,
        model_provider: provider.to_string(),
        model_version: config.gemini_model.clone(),
        project_id,
        prompt_version: "v1.0".to_string(),
        summary: payload.summary,
        language: payload.detected_language,
        category_candidate: payload.category_candidate,
        issue_candidate: payload.issue_candidate,
        location_candidate: payload.location_candidate,
        asset_candidate: payload.asset_candidate,
        structured_payload: payload_val,
        confidence: payload.understanding_confidence,
        created_at: now,
    }))
}

pub async fn get_understanding(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
) -> Result<Json<IncidentUnderstandingResponse>, AppError> {
    let row = sqlx::query_as::<_, IncidentUnderstandingRow>(
        r#"
        SELECT id, incident_id, model_provider, model_version, project_id, prompt_version,
               summary, language, category_candidate, issue_candidate, location_candidate,
               asset_candidate, structured_payload, confidence, created_at
        FROM incident_understandings
        WHERE incident_id = ?
        ORDER BY created_at DESC
        LIMIT 1
        "#,
    )
    .bind(&id)
    .fetch_optional(&pool)
    .await?;

    match row {
        Some(r) => {
            let loc_cand: Option<CandidateEntity> =
                serde_json::from_str(&r.location_candidate).ok();
            let ast_cand: Option<CandidateEntity> = serde_json::from_str(&r.asset_candidate).ok();
            let payload_val: serde_json::Value =
                serde_json::from_str(&r.structured_payload).unwrap_or_default();

            Ok(Json(IncidentUnderstandingResponse {
                id: r.id,
                incident_id: r.incident_id,
                model_provider: r.model_provider,
                model_version: r.model_version,
                project_id: r.project_id,
                prompt_version: r.prompt_version,
                summary: r.summary,
                language: r.language,
                category_candidate: r.category_candidate,
                issue_candidate: r.issue_candidate,
                location_candidate: loc_cand,
                asset_candidate: ast_cand,
                structured_payload: payload_val,
                confidence: r.confidence,
                created_at: r.created_at,
            }))
        }
        None => Err(AppError::NotFound(format!(
            "No understanding found for incident {}",
            id
        ))),
    }
}
