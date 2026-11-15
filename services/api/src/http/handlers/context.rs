use crate::audit::log_audit_event;
use crate::config::Config;
use crate::db::DbPool;
use crate::domain::context::{IncidentContextRow, OperationalContextResponse};
use crate::domain::incident::Incident;
use crate::domain::understanding::{GeminiStructuredPayload, IncidentUnderstandingRow};
use crate::errors::AppError;
use crate::knowledge::context_builder::ContextBuilder;
use crate::knowledge::okf::KnowledgeRegistry;
use axum::{
    extract::{Path, State},
    Json,
};
use chrono::Utc;
use serde_json::json;
use std::sync::Arc;
use uuid::Uuid;

pub async fn build_context(
    State((pool, config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
) -> Result<Json<OperationalContextResponse>, AppError> {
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

    let und_row = sqlx::query_as::<_, IncidentUnderstandingRow>(
        "SELECT * FROM incident_understandings WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
    )
    .bind(&id)
    .fetch_optional(&pool)
    .await?;

    let understanding_payload: Option<GeminiStructuredPayload> = und_row
        .as_ref()
        .and_then(|r| serde_json::from_str(&r.structured_payload).ok());

    let registry = KnowledgeRegistry::load_from_dir(&config.knowledge_base_dir);
    let builder = ContextBuilder::new(&registry);

    // Real history: verified resolutions at the same location/asset (learned memory).
    let loc_text = incident.location_id.clone().unwrap_or_default();
    let cat = understanding_payload
        .as_ref()
        .and_then(|u| u.category_candidate.clone())
        .unwrap_or_default();
    let asset_cand = understanding_payload
        .as_ref()
        .and_then(|u| u.asset_candidate.as_ref())
        .and_then(|a| a.candidate_id.clone())
        .unwrap_or_default();
    let past: Vec<(String, String, Option<String>, Option<f64>, String)> = sqlx::query_as(
        r#"SELECT incident_id, summary, technician_id, resolution_minutes, created_at
           FROM resolution_memory
           WHERE incident_id != ? AND ((location_id IS NOT NULL AND location_id != '' AND location_id = ?)
                 OR (asset_id IS NOT NULL AND asset_id != '' AND asset_id = ?)
                 OR (UPPER(category) = UPPER(?) AND ? = ''))
           ORDER BY created_at DESC LIMIT 5"#,
    )
    .bind(&id)
    .bind(&loc_text)
    .bind(&asset_cand)
    .bind(&cat)
    .bind(&loc_text)
    .fetch_all(&pool)
    .await
    .unwrap_or_default();
    let history: Vec<serde_json::Value> = past
        .into_iter()
        .map(|(iid, summary, tech, mins, at)| serde_json::json!({
            "incident_id": iid, "summary": summary, "technician_id": tech,
            "resolution_minutes": mins, "resolved_at": at, "source": "resolution_memory"}))
        .collect();

    let bundle = builder.build_context_bundle_with(
        &id,
        &incident.raw_signal,
        understanding_payload.as_ref(),
        incident.location_id.as_deref(),
        history,
    );

    let ctx_id = format!("ctx-{}", Uuid::new_v4().to_string()[..8].to_string());
    let now = Utc::now().to_rfc3339();

    let res_entities_json = serde_json::to_string(&bundle["resolved_entities"]).unwrap_or_default();
    let rels_json = serde_json::to_string(&bundle["relationships"]).unwrap_or_default();
    let facts_json = serde_json::to_string(&bundle["relevant_facts"]).unwrap_or_default();
    let procs_json = serde_json::to_string(&bundle["procedures"]).unwrap_or_default();
    let pols_json = serde_json::to_string(&bundle["policies"]).unwrap_or_default();
    let ppl_json = serde_json::to_string(&bundle["people"]).unwrap_or_default();
    let asts_json = serde_json::to_string(&bundle["assets"]).unwrap_or_default();
    let hist_json = serde_json::to_string(&bundle["history"]).unwrap_or_default();
    let ev_json = serde_json::to_string(&bundle["evidence"]).unwrap_or_default();
    let unc_json = serde_json::to_string(&bundle["uncertainties"]).unwrap_or_default();
    let payload_json = serde_json::to_string(&bundle).unwrap_or_default();

    sqlx::query(
        r#"
        INSERT INTO incident_contexts (
            id, incident_id, context_version, knowledge_version, resolved_entities,
            relationships, relevant_facts, procedures, policies, people, assets,
            history, evidence, uncertainties, structured_payload, created_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&ctx_id)
    .bind(&id)
    .bind("v1.0")
    .bind("okf-2026.09.26")
    .bind(&res_entities_json)
    .bind(&rels_json)
    .bind(&facts_json)
    .bind(&procs_json)
    .bind(&pols_json)
    .bind(&ppl_json)
    .bind(&asts_json)
    .bind(&hist_json)
    .bind(&ev_json)
    .bind(&unc_json)
    .bind(&payload_json)
    .bind(&now)
    .execute(&pool)
    .await?;

    log_audit_event(
        &pool,
        "CONTEXT_ASSEMBLED",
        "incident",
        &id,
        "system:context_engine",
        json!({
            "action": "BUILD_CONTEXT",
            "context_id": ctx_id,
            "knowledge_version": "okf-2026.09.26",
            "resolved_entities_count": bundle["resolved_entities"].as_array().map_or(0, |a| a.len()),
        }),
    )
    .await?;

    Ok(Json(OperationalContextResponse {
        id: ctx_id,
        incident_id: id,
        context_version: "v1.0".to_string(),
        knowledge_version: "okf-2026.09.26".to_string(),
        resolved_entities: bundle["resolved_entities"].clone(),
        relationships: bundle["relationships"].clone(),
        relevant_facts: bundle["relevant_facts"].clone(),
        procedures: bundle["procedures"].clone(),
        policies: bundle["policies"].clone(),
        people: bundle["people"].clone(),
        assets: bundle["assets"].clone(),
        history: bundle["history"].clone(),
        evidence: bundle["evidence"].clone(),
        uncertainties: bundle["uncertainties"].clone(),
        structured_payload: bundle,
        created_at: now,
    }))
}

pub async fn get_context(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
) -> Result<Json<OperationalContextResponse>, AppError> {
    let row = sqlx::query_as::<_, IncidentContextRow>(
        r#"
        SELECT id, incident_id, context_version, knowledge_version, resolved_entities,
               relationships, relevant_facts, procedures, policies, people, assets,
               history, evidence, uncertainties, structured_payload, created_at
        FROM incident_contexts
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
            let res_entities = serde_json::from_str(&r.resolved_entities).unwrap_or_default();
            let rels = serde_json::from_str(&r.relationships).unwrap_or_default();
            let facts = serde_json::from_str(&r.relevant_facts).unwrap_or_default();
            let procs = serde_json::from_str(&r.procedures).unwrap_or_default();
            let pols = serde_json::from_str(&r.policies).unwrap_or_default();
            let ppl = serde_json::from_str(&r.people).unwrap_or_default();
            let asts = serde_json::from_str(&r.assets).unwrap_or_default();
            let hist = serde_json::from_str(&r.history).unwrap_or_default();
            let ev = serde_json::from_str(&r.evidence).unwrap_or_default();
            let unc = serde_json::from_str(&r.uncertainties).unwrap_or_default();
            let payload = serde_json::from_str(&r.structured_payload).unwrap_or_default();

            Ok(Json(OperationalContextResponse {
                id: r.id,
                incident_id: r.incident_id,
                context_version: r.context_version,
                knowledge_version: r.knowledge_version,
                resolved_entities: res_entities,
                relationships: rels,
                relevant_facts: facts,
                procedures: procs,
                policies: pols,
                people: ppl,
                assets: asts,
                history: hist,
                evidence: ev,
                uncertainties: unc,
                structured_payload: payload,
                created_at: r.created_at,
            }))
        }
        None => Err(AppError::NotFound(format!(
            "No context bundle found for incident {}",
            id
        ))),
    }
}
