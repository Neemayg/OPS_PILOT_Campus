//! End-to-end operational lifecycle glue:
//! reporter intake -> dispatch -> technician acceptance/ETA -> proof ->
//! verification -> resolution memory (learning).
//!
//! Everything here builds on the existing incident/task/evidence/verification
//! tables and adds three small tables of its own (created idempotently).

use crate::db::DbPool;
use crate::domain::policy::ActorAuthority;
use crate::errors::AppError;
use crate::workflow::notification_service::NotificationService;
use crate::workflow::task_service::get_technician_roster;
use chrono::Utc;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use tracing::warn;

pub async fn ensure_schema(pool: &DbPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS incident_attachments (
            id TEXT PRIMARY KEY,
            incident_id TEXT NOT NULL,
            kind TEXT NOT NULL,
            storage_reference TEXT NOT NULL,
            mime_type TEXT NOT NULL,
            analysis TEXT NOT NULL DEFAULT '{}',
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_incident_attachments_incident ON incident_attachments (incident_id);

        CREATE TABLE IF NOT EXISTS task_field_status (
            task_id TEXT PRIMARY KEY,
            technician_id TEXT NOT NULL,
            eta_at TEXT,
            eta_note TEXT,
            accepted_at TEXT,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS resolution_memory (
            id TEXT PRIMARY KEY,
            incident_id TEXT NOT NULL,
            task_id TEXT NOT NULL UNIQUE,
            category TEXT NOT NULL,
            issue TEXT,
            location_id TEXT,
            asset_id TEXT,
            technician_id TEXT,
            priority TEXT,
            resolution_minutes REAL,
            eta_kept INTEGER,
            proof_provider TEXT,
            proof_confidence REAL,
            rework_count INTEGER NOT NULL DEFAULT 0,
            summary TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_resolution_memory_category ON resolution_memory (category);
        CREATE INDEX IF NOT EXISTS ix_resolution_memory_technician ON resolution_memory (technician_id);
        "#,
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub fn authority(role: &str) -> ActorAuthority {
    ActorAuthority::from_str(role)
}

/// Require at least `min` authority (SYSTEM always passes).
pub fn require_authority(role: &str, min: ActorAuthority, action: &str) -> Result<(), AppError> {
    if authority(role) >= min {
        Ok(())
    } else {
        Err(AppError::Forbidden(format!(
            "UNAUTHORIZED_ACTOR: Role '{}' cannot {}",
            role, action
        )))
    }
}

/// Best-effort in-app notification (never fails the calling workflow).
pub async fn notify(pool: &DbPool, recipient: &str, title: &str, message: &str, kind: &str, entity_type: &str, entity_id: &str) {
    let svc = NotificationService::new(Arc::new(pool.clone()));
    if let Err(e) = svc
        .send_notification(recipient, title, message, kind, entity_type, entity_id)
        .await
    {
        warn!(error = %e, recipient = %recipient, "Failed to send notification");
    }
}

/// Notify every active user holding one of `roles`.
pub async fn notify_roles(pool: &DbPool, roles: &[&str], title: &str, message: &str, kind: &str, entity_type: &str, entity_id: &str) {
    let ids: Vec<(String, String)> = sqlx::query_as("SELECT id, role FROM users WHERE is_active = 1")
        .fetch_all(pool)
        .await
        .unwrap_or_default();
    for (id, role) in ids {
        if roles.iter().any(|r| r.eq_ignore_ascii_case(&role)) {
            notify(pool, &id, title, message, kind, entity_type, entity_id).await;
        }
    }
}

pub async fn display_name(pool: &DbPool, user_id: &str) -> String {
    let name: Option<String> = sqlx::query_scalar("SELECT name FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten();
    name.or_else(|| {
        get_technician_roster()
            .into_iter()
            .find(|t| t.id == user_id)
            .map(|t| t.name)
    })
    .unwrap_or_else(|| user_id.to_string())
}

#[derive(Debug, Clone, Serialize)]
pub struct TechnicianCard {
    pub id: String,
    pub name: String,
    pub team: String,
    pub source: String,
    pub active_jobs: i64,
    pub completed_jobs: i64,
    pub category_completed: i64,
    pub avg_resolution_minutes: Option<f64>,
    pub rework_rate: Option<f64>,
    /// Higher is better. Learned from resolution memory + current load.
    pub score: f64,
    pub reasons: Vec<String>,
}

/// All active technicians (registered users + static roster), ranked for a
/// category using what the system has learned from verified resolutions.
pub async fn ranked_technicians(pool: &DbPool, category: Option<&str>) -> Result<Vec<TechnicianCard>, AppError> {
    let mut techs: Vec<(String, String, String, String)> = vec![];
    let users: Vec<(String, String, String, String, i64)> =
        sqlx::query_as("SELECT id, name, role, team, is_active FROM users")
            .fetch_all(pool)
            .await?;
    for (id, name, role, team, active) in users {
        if active == 1 && authority(&role) == ActorAuthority::Technician {
            techs.push((id, name, team, "registered".to_string()));
        }
    }
    for t in get_technician_roster() {
        if t.is_active && !techs.iter().any(|(id, ..)| id == &t.id) {
            techs.push((t.id, t.name, t.team, "roster".to_string()));
        }
    }

    let loads: Vec<(Option<String>, i64)> = sqlx::query_as(
        "SELECT assigned_to, COUNT(*) FROM tasks WHERE status IN ('assigned','accepted','in_progress') GROUP BY assigned_to",
    )
    .fetch_all(pool)
    .await?;
    let load: HashMap<String, i64> = loads.into_iter().filter_map(|(k, v)| k.map(|k| (k, v))).collect();

    let mem: Vec<(Option<String>, String, Option<f64>, i64)> = sqlx::query_as(
        "SELECT technician_id, category, resolution_minutes, rework_count FROM resolution_memory",
    )
    .fetch_all(pool)
    .await?;

    let cat_upper = category.map(|c| c.to_uppercase());
    let mut cards = vec![];
    for (id, name, team, source) in techs {
        let mine: Vec<&(Option<String>, String, Option<f64>, i64)> =
            mem.iter().filter(|m| m.0.as_deref() == Some(id.as_str())).collect();
        let completed = mine.len() as i64;
        let in_cat: Vec<_> = mine
            .iter()
            .filter(|m| cat_upper.as_deref().map_or(false, |c| m.1.to_uppercase() == c))
            .collect();
        let mins: Vec<f64> = mine.iter().filter_map(|m| m.2).collect();
        let avg = if mins.is_empty() { None } else { Some(mins.iter().sum::<f64>() / mins.len() as f64) };
        let reworks: i64 = mine.iter().map(|m| m.3).sum();
        let rework_rate = if completed > 0 { Some(reworks as f64 / completed as f64) } else { None };
        let active = *load.get(&id).unwrap_or(&0);

        let team_match = cat_upper.as_deref().map_or(false, |c| {
            let t = team.to_uppercase().replace(' ', "_");
            t.contains(c) || (c == "GENERAL_FACILITIES" && t.contains("GENERAL"))
        });

        let mut score = 50.0;
        let mut reasons = vec![];
        if team_match {
            score += 20.0;
            reasons.push(format!("Team matches {}", category.unwrap_or("")));
        }
        if !in_cat.is_empty() {
            score += (in_cat.len() as f64 * 8.0).min(24.0);
            reasons.push(format!("{} verified {} fixes", in_cat.len(), category.unwrap_or("").to_lowercase()));
        }
        if let Some(r) = rework_rate {
            score -= r * 30.0;
            if r > 0.0 {
                reasons.push(format!("Rework rate {:.0}%", r * 100.0));
            }
        }
        if let Some(a) = avg {
            if a < 120.0 {
                score += 6.0;
            }
            reasons.push(format!("Avg fix time {:.0} min", a));
        }
        score -= active as f64 * 10.0;
        if active > 0 {
            reasons.push(format!("{} active job(s)", active));
        } else {
            reasons.push("Available now".to_string());
        }

        cards.push(TechnicianCard {
            id,
            name,
            team,
            source,
            active_jobs: active,
            completed_jobs: completed,
            category_completed: in_cat.len() as i64,
            avg_resolution_minutes: avg,
            rework_rate,
            score,
            reasons,
        });
    }
    cards.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    Ok(cards)
}

/// Record the technician's acceptance and promised arrival time.
pub async fn record_acceptance(
    pool: &DbPool,
    task_id: &str,
    technician_id: &str,
    eta_minutes: Option<i64>,
    eta_note: Option<String>,
) -> Result<Option<String>, AppError> {
    let now = Utc::now();
    let eta_at = eta_minutes
        .filter(|m| *m > 0 && *m < 60 * 24 * 14)
        .map(|m| (now + chrono::Duration::minutes(m)).to_rfc3339());
    sqlx::query(
        r#"INSERT INTO task_field_status (task_id, technician_id, eta_at, eta_note, accepted_at, updated_at)
           VALUES (?, ?, ?, ?, ?, ?)
           ON CONFLICT(task_id) DO UPDATE SET technician_id = excluded.technician_id,
             eta_at = excluded.eta_at, eta_note = excluded.eta_note,
             accepted_at = excluded.accepted_at, updated_at = excluded.updated_at"#,
    )
    .bind(task_id)
    .bind(technician_id)
    .bind(&eta_at)
    .bind(&eta_note)
    .bind(now.to_rfc3339())
    .bind(now.to_rfc3339())
    .execute(pool)
    .await?;
    Ok(eta_at)
}

/// After a verified closure, store what happened so future dispatch and field
/// guidance can learn from it. Idempotent per task.
pub async fn record_resolution(pool: &DbPool, task_id: &str) -> Result<(), AppError> {
    let task: Option<(String, Option<String>, String, Option<String>)> = sqlx::query_as(
        "SELECT incident_id, assigned_to, created_at, completed_at FROM tasks WHERE id = ?",
    )
    .bind(task_id)
    .fetch_optional(pool)
    .await?;
    let Some((incident_id, technician_id, created_at, completed_at)) = task else {
        return Ok(());
    };

    let inc: Option<(String, Option<String>, Option<String>, String)> = sqlx::query_as(
        "SELECT raw_signal, location_id, asset_id, created_at FROM incidents WHERE id = ?",
    )
    .bind(&incident_id)
    .fetch_optional(pool)
    .await?;
    let (raw_signal, location_id, asset_id, incident_created) =
        inc.unwrap_or_default();

    let und: Option<(Option<String>, Option<String>, String)> = sqlx::query_as(
        "SELECT category_candidate, issue_candidate, location_candidate FROM incident_understandings WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
    )
    .bind(&incident_id)
    .fetch_optional(pool)
    .await?;
    let (category, issue) = und
        .map(|u| (u.0.unwrap_or_else(|| "GENERAL_FACILITIES".into()), u.1))
        .unwrap_or_else(|| ("GENERAL_FACILITIES".into(), None));
    let und_loc: Option<String> = sqlx::query_scalar(
        "SELECT CASE WHEN json_valid(location_candidate) THEN json_extract(location_candidate, '$.candidate_id') END FROM incident_understandings WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
    )
    .bind(&incident_id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
    .flatten();
    let und_ast: Option<String> = sqlx::query_scalar(
        "SELECT CASE WHEN json_valid(asset_candidate) THEN json_extract(asset_candidate, '$.candidate_id') END FROM incident_understandings WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
    )
    .bind(&incident_id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
    .flatten();

    let priority: Option<String> = sqlx::query_scalar(
        "SELECT recommended_priority FROM incident_decisions WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
    )
    .bind(&incident_id)
    .fetch_optional(pool)
    .await?;

    let parse = |s: &str| chrono::DateTime::parse_from_rfc3339(s).ok();
    let resolution_minutes = parse(&incident_created)
        .or_else(|| parse(&created_at))
        .map(|start| (Utc::now() - start.with_timezone(&Utc)).num_seconds() as f64 / 60.0);

    let field: Option<(Option<String>,)> =
        sqlx::query_as("SELECT eta_at FROM task_field_status WHERE task_id = ?")
            .bind(task_id)
            .fetch_optional(pool)
            .await?;
    let started_at: Option<String> =
        sqlx::query_scalar("SELECT started_at FROM tasks WHERE id = ?")
            .bind(task_id)
            .fetch_optional(pool)
            .await?
            .flatten();
    let eta_kept = match (field.and_then(|f| f.0), started_at) {
        (Some(eta), Some(start)) => match (parse(&eta), parse(&start)) {
            (Some(e), Some(s)) => Some(if s <= e + chrono::Duration::minutes(10) { 1 } else { 0 }),
            _ => None,
        },
        _ => None,
    };

    let proof: Option<(String, f64)> = sqlx::query_as(
        "SELECT model_provider, confidence FROM evidence_analyses ea JOIN evidence e ON e.id = ea.evidence_id WHERE ea.task_id = ? AND e.evidence_type = 'PHOTO' ORDER BY ea.created_at DESC LIMIT 1",
    )
    .bind(task_id)
    .fetch_optional(pool)
    .await?;
    let rework_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_events WHERE resource_id = ? AND event_type LIKE '%REWORK%'",
    )
    .bind(task_id)
    .fetch_one(pool)
    .await
    .unwrap_or(0);

    let tech_name = match &technician_id {
        Some(t) => display_name(pool, t).await,
        None => "unassigned".to_string(),
    };
    let summary = format!(
        "{} fixed by {} in {}{}",
        issue.clone().unwrap_or_else(|| category.clone()),
        tech_name,
        resolution_minutes.map(|m| format!("{:.0} min", m)).unwrap_or_else(|| "n/a".into()),
        if rework_count > 0 { format!(" after {} rework(s)", rework_count) } else { String::new() }
    );
    let _ = completed_at;

    sqlx::query(
        r#"INSERT OR REPLACE INTO resolution_memory (
            id, incident_id, task_id, category, issue, location_id, asset_id, technician_id,
            priority, resolution_minutes, eta_kept, proof_provider, proof_confidence,
            rework_count, summary, created_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
    )
    .bind(format!("mem-{}", &uuid::Uuid::new_v4().simple().to_string()[..10]))
    .bind(&incident_id)
    .bind(task_id)
    .bind(&category)
    .bind(&issue)
    .bind(und_loc.or(location_id))
    .bind(und_ast.or(asset_id))
    .bind(&technician_id)
    .bind(&priority)
    .bind(resolution_minutes)
    .bind(eta_kept)
    .bind(proof.as_ref().map(|p| p.0.clone()))
    .bind(proof.as_ref().map(|p| p.1))
    .bind(rework_count)
    .bind(&summary)
    .bind(Utc::now().to_rfc3339())
    .execute(pool)
    .await?;

    crate::audit::log_audit_event(
        pool,
        "RESOLUTION_LEARNED",
        "incident",
        &incident_id,
        "system:learning",
        json!({ "task_id": task_id, "category": category, "summary": summary, "raw_signal": raw_signal }),
    )
    .await?;
    Ok(())
}

/// Past verified fixes similar to this incident (same asset, else category).
pub async fn similar_fixes(pool: &DbPool, category: &str, asset_id: Option<&str>, exclude_incident: &str) -> Vec<Value> {
    let rows: Vec<(String, String, Option<String>, Option<String>, Option<f64>, i64, String, String)> = sqlx::query_as(
        r#"SELECT incident_id, category, asset_id, technician_id, resolution_minutes, rework_count, summary, created_at
           FROM resolution_memory
           WHERE incident_id != ? AND (UPPER(category) = UPPER(?) OR (asset_id IS NOT NULL AND asset_id = ?))
           ORDER BY (asset_id = ?) DESC, created_at DESC LIMIT 5"#,
    )
    .bind(exclude_incident)
    .bind(category)
    .bind(asset_id.unwrap_or(""))
    .bind(asset_id.unwrap_or(""))
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    rows.into_iter()
        .map(|r| {
            json!({
                "incident_id": r.0, "category": r.1, "asset_id": r.2, "technician_id": r.3,
                "resolution_minutes": r.4, "rework_count": r.5, "summary": r.6, "resolved_at": r.7,
                "same_asset": asset_id.is_some() && r.2.as_deref() == asset_id,
            })
        })
        .collect()
}

/// Aggregate view of what the system has learned from closed loops.
pub async fn insights(pool: &DbPool) -> Result<Value, AppError> {
    let rows: Vec<(String, i64, Option<f64>, Option<f64>, Option<f64>)> = sqlx::query_as(
        r#"SELECT category, COUNT(*), AVG(resolution_minutes), AVG(rework_count > 0),
                  AVG(CASE WHEN eta_kept IS NULL THEN NULL ELSE eta_kept END)
           FROM resolution_memory GROUP BY category ORDER BY COUNT(*) DESC"#,
    )
    .fetch_all(pool)
    .await?;
    let mut categories = vec![];
    for (cat, count, avg_min, rework, eta) in rows {
        let best = ranked_technicians(pool, Some(&cat))
            .await?
            .into_iter()
            .find(|t| t.category_completed > 0)
            .map(|t| json!({"id": t.id, "name": t.name, "fixes": t.category_completed}));
        categories.push(json!({
            "category": cat, "verified_resolutions": count, "avg_resolution_minutes": avg_min,
            "rework_rate": rework, "eta_kept_rate": eta, "best_technician": best,
        }));
    }
    let hotspots: Vec<(String, i64)> = sqlx::query_as(
        "SELECT COALESCE(asset_id, location_id, 'unknown'), COUNT(*) c FROM resolution_memory GROUP BY 1 HAVING c >= 2 ORDER BY c DESC LIMIT 5",
    )
    .fetch_all(pool)
    .await?;
    let recent: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT incident_id, summary, created_at FROM resolution_memory ORDER BY created_at DESC LIMIT 8",
    )
    .fetch_all(pool)
    .await?;
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM resolution_memory")
        .fetch_one(pool)
        .await?;
    Ok(json!({
        "total_learned_cycles": total,
        "categories": categories,
        "recurring_hotspots": hotspots.into_iter().map(|(k, c)| json!({"entity": k, "resolutions": c})).collect::<Vec<_>>(),
        "recent": recent.into_iter().map(|(i, s, t)| json!({"incident_id": i, "summary": s, "learned_at": t})).collect::<Vec<_>>(),
        "how_it_learns": [
            "Every verified closure is stored with category, asset, technician, time-to-fix, ETA kept and rework count.",
            "Dispatch suggestions rank technicians by verified fixes in the same category, rework rate, speed and current load.",
            "Technicians see the most similar past fixes (same asset first) on each new job.",
            "Assets with repeated resolutions are flagged as recurring hotspots on new reports."
        ]
    }))
}
