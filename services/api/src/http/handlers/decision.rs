use crate::ai::laya::LayaClient;
use crate::audit::log_audit_event;
use crate::config::Config;
use crate::db::DbPool;
use crate::domain::context::IncidentContextRow;
use crate::domain::decision::{
    IncidentDecisionRow, OperationalDecisionResponse, RecommendationPayload,
};
use crate::domain::incident::Incident;
use crate::domain::understanding::IncidentUnderstandingRow;
use crate::errors::AppError;
use axum::{
    extract::{Path, State},
    Json,
};
use chrono::Utc;
use serde_json::json;
use std::sync::Arc;
use uuid::Uuid;

pub async fn evaluate_decision(
    State((pool, config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
) -> Result<Json<OperationalDecisionResponse>, AppError> {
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

    // Check prerequisite: Gemini Understanding
    let und_row = sqlx::query_as::<_, IncidentUnderstandingRow>(
        "SELECT * FROM incident_understandings WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
    )
    .bind(&id)
    .fetch_optional(&pool)
    .await?;
    let und_exists = und_row.is_some();
    let und_val: Option<serde_json::Value> = und_row
        .as_ref()
        .and_then(|r| serde_json::from_str(&r.structured_payload).ok());

    // Check prerequisite: Operational Context
    let ctx_row = sqlx::query_as::<_, IncidentContextRow>(
        "SELECT * FROM incident_contexts WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
    )
    .bind(&id)
    .fetch_optional(&pool)
    .await?;

    if !und_exists || ctx_row.is_none() {
        return Err(AppError::UnprocessableEntity(
            "Prerequisites missing: Both Gemini Understanding and Operational Context must exist before generating a decision.".to_string(),
        ));
    }

    let ctx = ctx_row.unwrap();
    let ctx_val: serde_json::Value =
        serde_json::from_str(&ctx.structured_payload).unwrap_or_default();

    let laya_client = LayaClient::new(&config);
    let recommendation = laya_client
        .evaluate_decision_with_understanding(&id, &incident.raw_signal, &ctx_val, und_val.as_ref())
        .await?;

    let dec_id = format!("dec-{}", Uuid::new_v4().to_string()[..8].to_string());
    let now = Utc::now().to_rfc3339();
    let rec_payload_json = serde_json::to_string(&recommendation).unwrap_or_default();

    sqlx::query(
        r#"
        INSERT INTO incident_decisions (
            id, incident_id, context_id, model_provider, model_version, preset_version,
            recommended_priority, recommended_routing, requires_approval, escalation_level,
            confidence, reasoning, structured_payload, created_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&dec_id)
    .bind(&id)
    .bind(&ctx.id)
    .bind("laya_decision_engine")
    .bind("laya-v1.0")
    .bind("v1.0")
    .bind(&recommendation.recommended_priority)
    .bind(&recommendation.recommended_routing)
    .bind(if recommendation.requires_approval {
        1
    } else {
        0
    })
    .bind(&recommendation.escalation_level)
    .bind(recommendation.confidence)
    .bind(&recommendation.reasoning)
    .bind(&rec_payload_json)
    .bind(&now)
    .execute(&pool)
    .await?;

    log_audit_event(
        &pool,
        "DECISION_GENERATED",
        "incident",
        &id,
        "system:laya_engine",
        json!({
            "action": "GENERATE_DECISION",
            "decision_id": dec_id,
            "context_id": ctx.id,
            "recommended_priority": recommendation.recommended_priority,
            "recommended_routing": recommendation.recommended_routing,
            "requires_approval": recommendation.requires_approval,
            "escalation_level": recommendation.escalation_level,
            "confidence": recommendation.confidence,
        }),
    )
    .await?;

    Ok(Json(OperationalDecisionResponse {
        id: dec_id,
        incident_id: id,
        context_id: ctx.id,
        model_provider: "laya_decision_engine".to_string(),
        model_version: "laya-v1.0".to_string(),
        preset_version: "v1.0".to_string(),
        recommendation,
        created_at: now,
    }))
}

pub async fn get_decision(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
) -> Result<Json<OperationalDecisionResponse>, AppError> {
    let row = sqlx::query_as::<_, IncidentDecisionRow>(
        r#"
        SELECT id, incident_id, context_id, model_provider, model_version, preset_version,
               recommended_priority, recommended_routing, requires_approval, escalation_level,
               confidence, reasoning, structured_payload, created_at
        FROM incident_decisions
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
            let recommendation: RecommendationPayload = serde_json::from_str(&r.structured_payload)
                .unwrap_or(RecommendationPayload {
                    decision_id: r.id.clone(),
                    recommended_priority: r.recommended_priority,
                    recommended_routing: r.recommended_routing,
                    requires_approval: r.requires_approval == 1,
                    escalation_level: r.escalation_level,
                    confidence: r.confidence,
                    reasoning: r.reasoning,
                });

            Ok(Json(OperationalDecisionResponse {
                id: r.id,
                incident_id: r.incident_id,
                context_id: r.context_id,
                model_provider: r.model_provider,
                model_version: r.model_version,
                preset_version: r.preset_version,
                recommendation,
                created_at: r.created_at,
            }))
        }
        None => Err(AppError::NotFound(format!(
            "No decision recommendation found for incident {}",
            id
        ))),
    }
}
