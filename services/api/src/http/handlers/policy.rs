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
    State((pool, config)): State<(DbPool, Arc<Config>)>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<PolicyEvaluationResponse>, AppError> {
    let reporter: Option<Option<String>> =
        sqlx::query_scalar("SELECT reporter_id FROM incidents WHERE id = ?")
            .bind(&id)
            .fetch_optional(&pool)
            .await?;
    let fallback_actor = reporter
        .flatten()
        .unwrap_or_else(|| "supervisor-01".to_string());
    let (actor_id, actor_authority) =
        crate::auth::resolve_request_actor(&pool, &config, &headers, &fallback_actor).await?;
    Ok(Json(
        run_policy_evaluation(&pool, &id, actor_id, actor_authority).await?,
    ))
}

/// Evaluate the deterministic policy for an incident on behalf of an already
/// resolved actor. Used by the HTTP handler and by the server-side intake
/// pipeline (which evaluates as `SYSTEM`).
pub async fn run_policy_evaluation(
    pool: &DbPool,
    id: &str,
    actor_id: String,
    actor_authority: String,
) -> Result<PolicyEvaluationResponse, AppError> {
    let pool = pool.clone();
    let id = id.to_string();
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
    // Safety screen over the report and the AI's urgency/environment cues.
    let und_cues: String = serde_json::from_str::<serde_json::Value>(&und.structured_payload)
        .ok()
        .map(|v| {
            ["urgency_cues", "environmental_cues"]
                .iter()
                .filter_map(|k| v[*k].as_array())
                .flatten()
                .filter_map(|x| x.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default();
    let (is_safety_critical, is_tier3_action) = safety_screen(&raw_signal_lower, &und_cues.to_lowercase());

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

    Ok(PolicyEvaluationResponse {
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
    })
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

/// Returns `(safety_critical, tier3)` using whole-word phrases so that e.g.
/// "fireplace" or "back" don't trigger. Covers English and common Hinglish.
pub fn safety_screen(report: &str, ai_cues: &str) -> (bool, bool) {
    use crate::knowledge::resolver::contains_phrase;
    let text = format!("{} {}", report, ai_cues);
    let has = |phrases: &[&str]| phrases.iter().any(|p| contains_phrase(&text, p));

    let tier3 = has(&[
        "chemical", "chemical spill", "gas leak", "gas smell", "smell of gas", "electrical hazard",
        "live wire", "exposed wire", "exposed wires", "electrocuted", "electric shock", "karant",
        "structural crack", "ceiling collapse", "collapsed", "asbestos",
    ]);
    let trapped = has(&["trapped", "phans", "phanse", "phansa", "locked inside"])
        || (has(&["stuck", "atka", "atki", "band"]) && has(&["people", "person", "someone", "students", "inside", "log"]) && has(&["lift", "elevator"]));
    let critical = tier3
        || trapped
        || has(&[
            "spark", "sparks", "sparking", "fire", "on fire", "flames", "smoke", "smoking", "burning", "burning smell",
            "short circuit", "shock", "emergency", "injured", "injury", "bleeding", "flood", "flooding",
            "aag", "dhuan", "dhua", "jal raha", "jal rahi",
        ]);
    (critical, tier3)
}

#[cfg(test)]
mod tests {
    use super::safety_screen;

    #[test]
    fn safety_screen_cases() {
        assert!(safety_screen("lift in admin block stuck between floors, people inside", "").0);
        assert!(safety_screen("burning smell and sparks from the switchboard", "").0);
        assert!(safety_screen("lab mein gas smell aa rahi hai", "").1);
        assert!(safety_screen("switchboard se dhuan nikal raha hai", "").0);
        assert!(!safety_screen("ac leaking near the back door", "").0);
        assert!(!safety_screen("projector not working in the fireplace room", "").0);
        assert!(!safety_screen("tap leaking in washroom", "").0);
    }
}
