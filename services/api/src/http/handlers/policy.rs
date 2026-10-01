use crate::audit::log_audit_event;
use crate::config::Config;
use crate::db::DbPool;
use crate::domain::context::IncidentContextRow;
use crate::domain::decision::IncidentDecisionRow;
use crate::domain::incident::Incident;
use crate::domain::policy::{
    IncidentPolicyEvaluationRow, PolicyEvaluationInput, PolicyEvaluationResponse,
};
use crate::domain::understanding::IncidentUnderstandingRow;
use crate::errors::AppError;
use crate::policy::evaluator::PolicyEvaluator;
use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use chrono::Utc;
use serde_json::json;
use std::sync::Arc;
use uuid::Uuid;

pub async fn evaluate_policy(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<PolicyEvaluationResponse>, AppError> {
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

    // Retrieve Understanding prerequisite
    let und_row = sqlx::query_as::<_, IncidentUnderstandingRow>(
        "SELECT * FROM incident_understandings WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
    )
    .bind(&id)
    .fetch_optional(&pool)
    .await?;

    // Retrieve Context prerequisite
    let ctx_row = sqlx::query_as::<_, IncidentContextRow>(
        "SELECT * FROM incident_contexts WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
    )
    .bind(&id)
    .fetch_optional(&pool)
    .await?;

    // Retrieve Decision prerequisite
    let dec_row = sqlx::query_as::<_, IncidentDecisionRow>(
        "SELECT * FROM incident_decisions WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
    )
    .bind(&id)
    .fetch_optional(&pool)
    .await?;

    if und_row.is_none() || ctx_row.is_none() || dec_row.is_none() {
        return Err(AppError::UnprocessableEntity(
            "Prerequisites missing: Gemini Understanding, Operational Context, and Laya Decision must all exist prior to policy evaluation.".to_string(),
        ));
    }

    let und = und_row.unwrap();
    let ctx = ctx_row.unwrap();
    let dec = dec_row.unwrap();

    let raw_signal_lower = incident.raw_signal.to_lowercase();
    let is_safety_critical = raw_signal_lower.contains("spark")
        || raw_signal_lower.contains("fire")
        || raw_signal_lower.contains("emergency")
        || raw_signal_lower.contains("chemical");

    let is_tier3_action =
        raw_signal_lower.contains("chemical") || raw_signal_lower.contains("electrical hazard");

    let raw_actor_id = headers
        .get("x-actor-id")
        .and_then(|h| h.to_str().ok())
        .unwrap_or_else(|| {
            incident
                .reporter_id
                .as_deref()
                .unwrap_or("supervisor-01")
        });

    let (actor_id, actor_authority) = match crate::workflow::user_service::UserService::resolve_actor(&pool, raw_actor_id).await {
        Ok(u) => (u.id, u.role),
        Err(_) => (raw_actor_id.to_string(), "SUPERVISOR".to_string()),
    };

    let input = PolicyEvaluationInput {
        incident_id: id.clone(),
        decision_id: dec.id.clone(),
        context_id: ctx.id.clone(),
        actor_id,
        actor_authority,
        proposed_action: "CREATE_TASK".to_string(),
        recommended_priority: dec.recommended_priority.clone(),
        recommended_routing: dec.recommended_routing.clone(),
        requires_approval: dec.requires_approval == 1,
        escalation_level: dec.escalation_level.clone(),
        laya_confidence: dec.confidence,
        understanding_confidence: Some(und.confidence),
        is_safety_critical,
        is_tier3_action,
        has_unresolved_entities: ctx.resolved_entities == "[]",
        policy_version: "POL-CAMPUSOPS-v1.0".to_string(),
    };

    let result = PolicyEvaluator::evaluate(&input);
    let eval_id = format!("pol-eval-{}", Uuid::new_v4().to_string()[..8].to_string());
    let now = Utc::now().to_rfc3339();

    let perm_actions_json = serde_json::to_string(&result.permitted_actions).unwrap_or_default();
    let block_actions_json = serde_json::to_string(&result.blocked_actions).unwrap_or_default();
    let matched_rules_json = serde_json::to_string(&result.matched_rules).unwrap_or_default();
    let rule_trace_json = serde_json::to_string(&result.rule_trace).unwrap_or_default();

    sqlx::query(
        r#"
        INSERT INTO incident_policy_evaluations (
            id, incident_id, decision_id, context_id, policy_version, result,
            permitted_actions, blocked_actions, required_authority, matched_rules,
            rule_trace, conflict_details, created_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&eval_id)
    .bind(&id)
    .bind(&dec.id)
    .bind(&ctx.id)
    .bind("POL-CAMPUSOPS-v1.0")
    .bind(&result.result)
    .bind(&perm_actions_json)
    .bind(&block_actions_json)
    .bind(&result.required_authority)
    .bind(&matched_rules_json)
    .bind(&rule_trace_json)
    .bind(None::<String>)
    .bind(&now)
    .execute(&pool)
    .await?;

    log_audit_event(
        &pool,
        "POLICY_EVALUATED",
        "incident",
        &id,
        "system:policy_engine",
        json!({
            "action": "EVALUATE_POLICY",
            "evaluation_id": eval_id,
            "policy_version": "POL-CAMPUSOPS-v1.0",
            "result": result.result,
            "required_authority": result.required_authority,
            "matched_rules": result.matched_rules,
        }),
    )
    .await?;

    Ok(Json(PolicyEvaluationResponse {
        id: eval_id,
        incident_id: id,
        decision_id: dec.id,
        context_id: ctx.id,
        policy_version: "POL-CAMPUSOPS-v1.0".to_string(),
        result: result.result,
        permitted_actions: result.permitted_actions,
        blocked_actions: result.blocked_actions,
        required_authority: result.required_authority,
        matched_rules: result.matched_rules,
        rule_trace: result.rule_trace,
        conflict_details: None,
        created_at: now,
    }))
}

pub async fn get_policy_evaluation(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
) -> Result<Json<PolicyEvaluationResponse>, AppError> {
    let row = sqlx::query_as::<_, IncidentPolicyEvaluationRow>(
        r#"
        SELECT id, incident_id, decision_id, context_id, policy_version, result,
               permitted_actions, blocked_actions, required_authority, matched_rules,
               rule_trace, conflict_details, created_at
        FROM incident_policy_evaluations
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
            let perm_actions = serde_json::from_str(&r.permitted_actions).unwrap_or_default();
            let block_actions = serde_json::from_str(&r.blocked_actions).unwrap_or_default();
            let matched = serde_json::from_str(&r.matched_rules).unwrap_or_default();
            let trace = serde_json::from_str(&r.rule_trace).unwrap_or_default();

            Ok(Json(PolicyEvaluationResponse {
                id: r.id,
                incident_id: r.incident_id,
                decision_id: r.decision_id,
                context_id: r.context_id,
                policy_version: r.policy_version,
                result: r.result,
                permitted_actions: perm_actions,
                blocked_actions: block_actions,
                required_authority: r.required_authority,
                matched_rules: matched,
                rule_trace: trace,
                conflict_details: None,
                created_at: r.created_at,
            }))
        }
        None => Err(AppError::NotFound(format!(
            "No policy evaluation found for incident {}",
            id
        ))),
    }
}
