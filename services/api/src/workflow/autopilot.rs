//! OpsPilot AI autopilot: the AI makes the operational calls (dispatch,
//! verification, rework). Humans are pulled in only when the AI cannot decide
//! safely, and an admin can override any AI decision.
//!
//! Every call is recorded in `ai_decisions` with its confidence and reasons.

use crate::config::Config;
use crate::db::DbPool;
use crate::domain::task::{ApproveTaskRequest, AssignTaskRequest};
use crate::errors::AppError;
use crate::workflow::lifecycle_service as lc;
use crate::workflow::task_service::TaskWorkflowService;
use crate::workflow::verification_service::VerificationWorkflowService;
use chrono::Utc;
use serde_json::{json, Value};
use std::sync::Arc;
use tracing::{info, warn};

pub const AI_ACTOR: &str = "opspilot-ai";
pub const AI_AUTHORITY: &str = "SYSTEM";
/// Minimum understanding confidence for autonomous dispatch.
const MIN_UNDERSTANDING: f64 = 0.6;
/// Minimum vision confidence to auto-close or auto-reject a fix.
const MIN_PROOF_CONFIDENCE: f64 = 0.7;

pub async fn ensure_schema(pool: &DbPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS ai_decisions (
            id TEXT PRIMARY KEY,
            incident_id TEXT NOT NULL,
            task_id TEXT,
            kind TEXT NOT NULL,
            outcome TEXT NOT NULL,
            summary TEXT NOT NULL,
            confidence REAL,
            reasons TEXT NOT NULL DEFAULT '[]',
            needs_human INTEGER NOT NULL DEFAULT 0,
            overridable INTEGER NOT NULL DEFAULT 0,
            resolved_by TEXT,
            resolution TEXT,
            resolved_at TEXT,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_ai_decisions_incident ON ai_decisions (incident_id);
        CREATE INDEX IF NOT EXISTS ix_ai_decisions_open ON ai_decisions (needs_human, resolved_at);
        "#,
    )
    .execute(pool)
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn record(
    pool: &DbPool,
    incident_id: &str,
    task_id: Option<&str>,
    kind: &str,
    outcome: &str,
    summary: &str,
    confidence: Option<f64>,
    reasons: &[String],
    needs_human: bool,
    overridable: bool,
) -> String {
    let id = format!("AID-{}", &uuid::Uuid::new_v4().simple().to_string()[..10].to_uppercase());
    // A new decision supersedes earlier open human-review items for the same incident+kind.
    let _ = sqlx::query(
        "UPDATE ai_decisions SET resolved_by = ?, resolution = 'superseded', resolved_at = ? WHERE incident_id = ? AND kind = ? AND resolved_at IS NULL AND needs_human = 1",
    )
    .bind(AI_ACTOR)
    .bind(Utc::now().to_rfc3339())
    .bind(incident_id)
    .bind(kind)
    .execute(pool)
    .await;
    let res = sqlx::query(
        "INSERT INTO ai_decisions (id, incident_id, task_id, kind, outcome, summary, confidence, reasons, needs_human, overridable, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(incident_id)
    .bind(task_id)
    .bind(kind)
    .bind(outcome)
    .bind(summary)
    .bind(confidence)
    .bind(json!(reasons).to_string())
    .bind(needs_human as i64)
    .bind(overridable as i64)
    .bind(Utc::now().to_rfc3339())
    .execute(pool)
    .await;
    if let Err(e) = res {
        warn!(error = %e, "Failed to record AI decision");
    }
    let _ = crate::audit::log_audit_event(
        pool,
        &format!("AI_{}", kind),
        "incident",
        incident_id,
        "system:opspilot-ai",
        json!({"decision_id": id, "task_id": task_id, "outcome": outcome, "summary": summary,
               "confidence": confidence, "reasons": reasons, "needs_human": needs_human}),
    )
    .await;
    if needs_human {
        lc::notify_roles(pool, &["ADMIN"], "OpsPilot needs a human decision",
            &format!("{}: {}", incident_id, summary), "AI_NEEDS_HUMAN", "incident", incident_id).await;
    }
    id
}

/// Mark open human-review decisions for an incident as handled.
pub async fn resolve_open(pool: &DbPool, incident_id: &str, kind: Option<&str>, by: &str, resolution: &str) {
    let q = match kind {
        Some(_) => "UPDATE ai_decisions SET resolved_by = ?, resolution = ?, resolved_at = ? WHERE incident_id = ? AND kind = ? AND resolved_at IS NULL AND (needs_human = 1 OR overridable = 1)",
        None => "UPDATE ai_decisions SET resolved_by = ?, resolution = ?, resolved_at = ? WHERE incident_id = ? AND resolved_at IS NULL AND (needs_human = 1 OR overridable = 1)",
    };
    let mut query = sqlx::query(q).bind(by).bind(resolution).bind(Utc::now().to_rfc3339()).bind(incident_id);
    if let Some(k) = kind {
        query = query.bind(k);
    }
    let _ = query.execute(pool).await;
}

/// Notify technician + reporter that a job was dispatched.
pub async fn notify_dispatch(pool: &DbPool, incident_id: &str, task_id: &str, technician_id: &str, by_ai: bool) {
    let tech_name = lc::display_name(pool, technician_id).await;
    let summary: String = sqlx::query_scalar("SELECT raw_signal FROM incidents WHERE id = ?")
        .bind(incident_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .unwrap_or_default();
    lc::notify(pool, technician_id, "New job assigned",
        &format!("{}{}: {}", if by_ai { "OpsPilot assigned you " } else { "" }, incident_id, summary.chars().take(140).collect::<String>()),
        "TASK_ASSIGNED", "task", task_id).await;
    let reporter: Option<Option<String>> = sqlx::query_scalar("SELECT reporter_id FROM incidents WHERE id = ?")
        .bind(incident_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten();
    if let Some(Some(r)) = reporter {
        lc::notify(pool, &r, "Technician assigned",
            &format!("{} has been assigned to your report {}. You'll see their arrival time once they accept.", tech_name, incident_id),
            "TASK_ASSIGNED", "incident", incident_id).await;
    }
}

/// After a verified closure: learn from it and tell reporter + technician.
pub async fn on_verified(pool: &DbPool, task_id: &str, incident_id: &str, assignee: Option<&str>, by_ai: bool) {
    if let Err(e) = lc::record_resolution(pool, task_id).await {
        warn!(error = %e, task_id = %task_id, "Failed to record resolution memory");
    }
    let reporter: Option<Option<String>> = sqlx::query_scalar("SELECT reporter_id FROM incidents WHERE id = ?")
        .bind(incident_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten();
    if let Some(Some(r)) = reporter {
        lc::notify(pool, &r, "Resolved & verified",
            &format!("Your report {} has been fixed and verified{}. Thank you for reporting it.", incident_id, if by_ai { " by OpsPilot" } else { "" }),
            "INCIDENT_RESOLVED", "incident", incident_id).await;
    }
    if let Some(t) = assignee {
        lc::notify(pool, t, "Work verified", &format!("Your fix for {} was verified.", incident_id), "TASK_VERIFIED", "task", task_id).await;
    }
}

/// AI dispatch: approve and assign the best-qualified technician.
/// Returns the AI decision id.
pub async fn auto_dispatch(pool: &DbPool, incident_id: &str) -> Result<String, AppError> {
    let policy: Option<String> = sqlx::query_scalar(
        "SELECT result FROM incident_policy_evaluations WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
    )
    .bind(incident_id)
    .fetch_optional(pool)
    .await?;
    let task: Option<(String, String)> = sqlx::query_as(
        "SELECT id, status FROM tasks WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
    )
    .bind(incident_id)
    .fetch_optional(pool)
    .await?;
    let und: Option<(Option<String>, f64)> = sqlx::query_as(
        "SELECT category_candidate, confidence FROM incident_understandings WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
    )
    .bind(incident_id)
    .fetch_optional(pool)
    .await?;
    let (category, und_conf) = und.map(|u| (u.0.unwrap_or_else(|| "GENERAL_FACILITIES".into()), u.1)).unwrap_or(("GENERAL_FACILITIES".into(), 0.0));

    let human = |summary: String, reasons: Vec<String>| async move {
        Ok::<String, AppError>(record(pool, incident_id, None, "DISPATCH", "NEEDS_HUMAN", &summary, Some(und_conf), &reasons, true, false).await)
    };

    match policy.as_deref() {
        Some("ESCALATE") => {
            return human(
                "Safety escalation: an authorized admin must take responsibility before dispatch".into(),
                vec!["Safety-critical or tier-3 report (policy POL-CAMPUSOPS-SAFETY-001)".into(), "OpsPilot never dispatches safety-critical work autonomously".into()],
            ).await;
        }
        Some("ALLOW") | Some("REQUIRES_APPROVAL") => {}
        Some(other) => return human(format!("Policy result {} needs a human decision", other), vec![format!("Policy result: {}", other)]).await,
        None => return human("The AI pipeline did not finish for this report".into(), vec!["No policy evaluation".into()]).await,
    }
    let Some((task_id, status)) = task else {
        return human("No task could be created automatically".into(), vec!["Task creation failed".into()]).await;
    };
    if !matches!(status.as_str(), "pending_approval" | "open") {
        return Ok(String::new()); // already dispatched / in progress
    }
    if und_conf < MIN_UNDERSTANDING {
        return human(
            format!("Not confident enough about the report ({:.0}%) to dispatch alone", und_conf * 100.0),
            vec![format!("Understanding confidence {:.0}% < {:.0}%", und_conf * 100.0, MIN_UNDERSTANDING * 100.0)],
        ).await;
    }

    let ranked = lc::ranked_technicians(pool, Some(&category)).await?;
    let pick = ranked.iter().find(|t| {
        t.category_completed > 0 || t.reasons.iter().any(|r| r.starts_with("Team matches"))
    });
    let Some(tech) = pick.cloned() else {
        return human(
            format!("No qualified {} technician is available", category.replace('_', " ").to_lowercase()),
            vec!["No technician with a matching team or verified fixes in this category".into()],
        ).await;
    };

    if status == "pending_approval" {
        TaskWorkflowService::approve_task(pool, &task_id,
            ApproveTaskRequest { comments: Some("Approved by OpsPilot AI (policy allows supervised automation)".into()) },
            AI_ACTOR, AI_AUTHORITY).await?;
    }
    TaskWorkflowService::assign_task(pool, &task_id, AssignTaskRequest { assignee_id: Some(tech.id.clone()) }, AI_ACTOR, AI_AUTHORITY).await?;
    notify_dispatch(pool, incident_id, &task_id, &tech.id, true).await;

    let mut reasons = vec![format!("Category {} (understanding {:.0}%)", category, und_conf * 100.0)];
    reasons.extend(tech.reasons.iter().cloned());
    if let Some(runner_up) = ranked.iter().find(|t| t.id != tech.id) {
        reasons.push(format!("Next best: {} (score {:.0} vs {:.0})", runner_up.name, runner_up.score, tech.score));
    }
    info!(incident_id = %incident_id, technician = %tech.id, "OpsPilot AI dispatched");
    Ok(record(pool, incident_id, Some(&task_id), "DISPATCH", "ASSIGNED",
        &format!("Assigned to {}", tech.name), Some(und_conf), &reasons, false, true).await)
}

/// AI verification after the technician marks a job fixed.
pub async fn auto_verify(pool: &DbPool, config: &Arc<Config>, task_id: &str) -> Result<String, AppError> {
    let (incident_id, assignee): (String, Option<String>) =
        sqlx::query_as("SELECT incident_id, assigned_to FROM tasks WHERE id = ?")
            .bind(task_id)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Task {} not found", task_id)))?;

    let eval = VerificationWorkflowService::evaluate_verification(pool, config, task_id).await?;
    let photos: Vec<(String, f64, String, String)> = sqlx::query_as(
        r#"SELECT ea.model_provider, ea.confidence, ea.contradictions, ea.observations
           FROM evidence_analyses ea JOIN evidence e ON e.id = ea.evidence_id
           WHERE ea.task_id = ? AND e.evidence_type = 'PHOTO' ORDER BY ea.created_at DESC"#,
    )
    .bind(task_id)
    .fetch_all(pool)
    .await?;
    let all_contradictions: Vec<String> = sqlx::query_scalar::<_, String>("SELECT contradictions FROM evidence_analyses WHERE task_id = ?")
        .bind(task_id)
        .fetch_all(pool)
        .await?
        .iter()
        .flat_map(|c| serde_json::from_str::<Vec<String>>(c).unwrap_or_default())
        .collect();
    let latest_ai = photos.iter().find(|p| p.0 == "google_gemini");
    let ai_conf = latest_ai.map(|p| p.1);
    let observations: Vec<String> = latest_ai
        .map(|p| serde_json::from_str::<Vec<String>>(&p.3).unwrap_or_default())
        .unwrap_or_default();

    // 1. Missing proof -> back to technician.
    if eval.result == "EVIDENCE_INCOMPLETE" || photos.is_empty() {
        let reason = "OpsPilot AI: a proof photo of the fixed problem is required before this job can be closed.";
        VerificationWorkflowService::request_rework(pool, config, task_id, reason, AI_ACTOR, AI_AUTHORITY).await?;
        lc::notify(pool, assignee.as_deref().unwrap_or(""), "Proof photo needed", reason, "TASK_REWORK", "task", task_id).await;
        return Ok(record(pool, &incident_id, Some(task_id), "VERIFY", "REWORK", "Sent back: no proof photo",
            None, &["No proof photo submitted".to_string()], false, false).await);
    }

    // 2. Clear failure (AI vision or technician's own note) -> rework, admin may override.
    if eval.result == "REWORK_REQUIRED" && !all_contradictions.is_empty() {
        let from_ai_vision = latest_ai.map_or(false, |p| p.1 >= MIN_PROOF_CONFIDENCE && p.2 != "[]");
        let from_note = all_contradictions.iter().any(|c| c.starts_with("Technician note"));
        if from_ai_vision || from_note {
            let reason = format!("OpsPilot AI checked the proof and the problem does not look fixed: {}", all_contradictions.join("; "));
            VerificationWorkflowService::request_rework(pool, config, task_id, &reason, AI_ACTOR, AI_AUTHORITY).await?;
            if let Some(t) = &assignee {
                lc::notify(pool, t, "Rework requested by OpsPilot", &reason, "TASK_REWORK", "task", task_id).await;
            }
            return Ok(record(pool, &incident_id, Some(task_id), "VERIFY", "REWORK",
                "Sent back for rework: proof does not show the problem fixed", ai_conf, &all_contradictions, false, true).await);
        }
    }

    // 3. Confident pass -> close.
    let confident_pass = matches!(eval.result.as_str(), "READY_FOR_APPROVAL" | "VERIFIED" | "APPROVED")
        && all_contradictions.is_empty()
        && ai_conf.map_or(false, |c| c >= MIN_PROOF_CONFIDENCE);
    if confident_pass {
        let comment = format!("Verified by OpsPilot AI ({:.0}% confidence). {}", ai_conf.unwrap_or(0.0) * 100.0,
            observations.iter().take(2).cloned().collect::<Vec<_>>().join(" "));
        VerificationWorkflowService::verify_task_approval(pool, config, task_id, Some(comment), AI_ACTOR, AI_AUTHORITY).await?;
        on_verified(pool, task_id, &incident_id, assignee.as_deref(), true).await;
        let mut reasons = vec![format!("Proof photo checked against the reported problem ({:.0}% confidence)", ai_conf.unwrap_or(0.0) * 100.0)];
        reasons.extend(observations.into_iter().take(3));
        return Ok(record(pool, &incident_id, Some(task_id), "VERIFY", "VERIFIED", "Fix verified and closed", ai_conf, &reasons, false, true).await);
    }

    // 4. Unsure -> human.
    let why = if latest_ai.is_none() {
        "the AI could not read the proof photo (vision unavailable)".to_string()
    } else if !all_contradictions.is_empty() {
        format!("the AI found possible issues but is not confident ({:.0}%)", ai_conf.unwrap_or(0.0) * 100.0)
    } else {
        format!("the AI's confidence ({:.0}%) is below {:.0}%", ai_conf.unwrap_or(0.0) * 100.0, MIN_PROOF_CONFIDENCE * 100.0)
    };
    let mut reasons = vec![format!("Verification engine: {}", eval.result)];
    reasons.extend(all_contradictions);
    Ok(record(pool, &incident_id, Some(task_id), "VERIFY", "NEEDS_HUMAN",
        &format!("Please check this fix: {}", why), ai_conf, &reasons, true, false).await)
}

/// Admin override of an AI decision (rework or close).
pub async fn override_decision(
    pool: &DbPool,
    config: &Arc<Config>,
    decision_id: &str,
    actor_id: &str,
    actor_role: &str,
    reason: &str,
) -> Result<Value, AppError> {
    lc::require_authority(actor_role, crate::domain::policy::ActorAuthority::FacilitiesManager, "override OpsPilot AI decisions")?;
    let reason = reason.trim();
    if reason.len() < 5 {
        return Err(AppError::BadRequest("A reason of at least 5 characters is required".into()));
    }
    let (incident_id, task_id, kind, outcome): (String, Option<String>, String, String) = sqlx::query_as(
        "SELECT incident_id, task_id, kind, outcome FROM ai_decisions WHERE id = ?",
    )
    .bind(decision_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("AI decision not found".into()))?;
    let task_id = task_id.ok_or_else(|| AppError::Conflict("This decision has no task to override".into()))?;
    let status: String = sqlx::query_scalar("SELECT status FROM tasks WHERE id = ?").bind(&task_id).fetch_one(pool).await?;
    let assignee: Option<String> = sqlx::query_scalar("SELECT assigned_to FROM tasks WHERE id = ?").bind(&task_id).fetch_one(pool).await?;

    let result = match (kind.as_str(), outcome.as_str()) {
        // AI sent it back (or couldn't decide) -> admin closes it.
        ("VERIFY", "REWORK") | ("VERIFY", "NEEDS_HUMAN") => {
            if status == "in_progress" {
                TaskWorkflowService::complete_task(pool, &task_id, actor_id).await?;
            }
            let t = VerificationWorkflowService::verify_task_approval_with_override(
                pool, config, &task_id, Some(format!("Admin override of OpsPilot AI: {}", reason)),
                actor_id, actor_role, Some(reason.to_string())).await?;
            on_verified(pool, &task_id, &incident_id, assignee.as_deref(), false).await;
            json!({"action": "closed", "task": t})
        }
        // AI closed it -> admin reopens for rework.
        ("VERIFY", "VERIFIED") => {
            return Err(AppError::Conflict("Reopening a verified job is done from the outcome screen (reopen)".into()));
        }
        // AI assigned a technician -> admin chooses another via dispatch.
        ("DISPATCH", _) => {
            return Err(AppError::BadRequest("To change the AI's technician choice, use Reassign".into()));
        }
        _ => return Err(AppError::BadRequest("This decision cannot be overridden".into())),
    };
    sqlx::query("UPDATE ai_decisions SET resolved_by = ?, resolution = ?, resolved_at = ? WHERE id = ?")
        .bind(actor_id)
        .bind(format!("override: {}", reason))
        .bind(Utc::now().to_rfc3339())
        .bind(decision_id)
        .execute(pool)
        .await?;
    resolve_open(pool, &incident_id, Some("VERIFY"), actor_id, "override").await;
    crate::audit::log_audit_event(pool, "AI_DECISION_OVERRIDDEN", "incident", &incident_id, actor_id,
        json!({"decision_id": decision_id, "kind": kind, "ai_outcome": outcome, "reason": reason})).await?;
    Ok(result)
}

/// AI decisions for the admin feed.
pub async fn list_decisions(pool: &DbPool, limit: i64) -> Result<Vec<Value>, AppError> {
    let rows: Vec<(String, String, Option<String>, String, String, String, Option<f64>, String, i64, i64, Option<String>, Option<String>, Option<String>, String)> = sqlx::query_as(
        "SELECT id, incident_id, task_id, kind, outcome, summary, confidence, reasons, needs_human, overridable, resolved_by, resolution, resolved_at, created_at FROM ai_decisions ORDER BY created_at DESC LIMIT ?",
    )
    .bind(limit)
    .fetch_all(pool)
    .await?;
    let mut out = vec![];
    for r in rows {
        let task_status: Option<String> = match &r.2 {
            Some(t) => sqlx::query_scalar("SELECT status FROM tasks WHERE id = ?").bind(t).fetch_optional(pool).await?,
            None => None,
        };
        let signal: Option<String> = sqlx::query_scalar("SELECT raw_signal FROM incidents WHERE id = ?").bind(&r.1).fetch_optional(pool).await?;
        let overridable_now = r.9 == 1 && r.12.is_none() && r.3 == "VERIFY" && r.4 == "REWORK"
            && matches!(task_status.as_deref(), Some("in_progress") | Some("awaiting_verification"));
        out.push(json!({
            "id": r.0, "incident_id": r.1, "task_id": r.2, "kind": r.3, "outcome": r.4, "summary": r.5,
            "confidence": r.6, "reasons": serde_json::from_str::<Value>(&r.7).unwrap_or(json!([])),
            "needs_human": r.8 == 1, "can_override": overridable_now,
            "resolved_by": r.10, "resolution": r.11, "resolved_at": r.12, "created_at": r.13,
            "task_status": task_status, "incident_summary": signal.map(|s| s.chars().take(160).collect::<String>()),
        }));
    }
    Ok(out)
}
