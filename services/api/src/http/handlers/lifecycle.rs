//! Role-based end-to-end lifecycle endpoints:
//! reporter intake (voice/photo) -> automated AI pipeline -> admin dispatch ->
//! technician accept + ETA -> proof photo -> verification -> learning.

use crate::ai::gemini::GeminiClient;
use crate::audit::log_audit_event;
use crate::auth::resolve_request_actor;
use crate::config::Config;
use crate::db::DbPool;
use crate::domain::policy::ActorAuthority;
use crate::domain::task::{ApproveTaskRequest, AssignTaskRequest, CreateTaskRequest};
use crate::errors::AppError;
use crate::storage::{local::LocalEvidenceStorage, EvidenceStorage};
use crate::workflow::lifecycle_service as lc;
use crate::workflow::task_service::TaskWorkflowService;
use axum::{
    body::Body,
    extract::{Path, State},
    http::{header, HeaderMap, StatusCode},
    response::Response,
    Json,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use chrono::Utc;
use rand::Rng;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
use tracing::{info, warn};

type St = State<(DbPool, Arc<Config>)>;

fn decode_b64(data: &str) -> Result<Vec<u8>, AppError> {
    let raw = data.split_once(";base64,").map(|(_, b)| b).unwrap_or(data);
    STANDARD
        .decode(raw.trim())
        .map_err(|e| AppError::BadRequest(format!("INVALID_BASE64: {}", e)))
}

fn mime_or(m: &Option<String>, data: &str, default: &str) -> String {
    if let Some(m) = m.as_ref().filter(|m| !m.is_empty()) {
        return m.clone();
    }
    data.strip_prefix("data:")
        .and_then(|r| r.split_once(';'))
        .map(|(m, _)| m.to_string())
        .unwrap_or_else(|| default.to_string())
}

// ---------------------------------------------------------------------------
// Intake: image parsing & voice transcription
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct AnalyzeImageRequest {
    pub content_base64: String,
    pub mime_type: Option<String>,
    pub note: Option<String>,
}

async fn analyze_image_bytes(config: &Config, mime: &str, bytes: &[u8], note: &str) -> Value {
    let gemini = GeminiClient::new(config);
    if !gemini.is_live() {
        return json!({
            "provider": "unavailable",
            "description": null,
            "detected_text": null,
            "message": "Photo attached. Automatic image reading needs GEMINI_API_KEY on the backend; please describe the problem in words.",
        });
    }
    let prompt = format!(
        "You help a campus facilities team triage maintenance reports. Look at this photo submitted by a reporter.\n\
Reporter note (may be empty): {note}\n\
Return ONLY JSON: {{\"description\": string (one or two plain sentences describing the visible problem), \
\"detected_text\": string (any readable text in the image such as room numbers, asset tags, signs, error codes; empty string if none), \
\"suggested_category\": one of HVAC|ELECTRICAL|PLUMBING|AV_IT|GENERAL_FACILITIES, \"suggested_issue\": string, \
\"location_hint\": string or null, \"asset_tag\": string or null (equipment/asset ID printed on the unit, e.g. AC-204), \"hazards\": [string], \"confidence\": number 0..1}}"
    );
    match gemini.generate_json(&prompt, Some((mime, bytes))).await {
        Ok(mut v) => {
            v["provider"] = json!("google_gemini");
            v
        }
        Err(e) => {
            warn!(error = %e, "Image analysis failed");
            json!({
                "provider": "error",
                "message": format!("Image could not be analysed automatically ({}). Please describe the problem in words.", e),
            })
        }
    }
}

/// POST /api/v1/intake/analyze-image
pub async fn analyze_image(
    State((_pool, config)): St,
    Json(req): Json<AnalyzeImageRequest>,
) -> Result<Json<Value>, AppError> {
    let bytes = decode_b64(&req.content_base64)?;
    if bytes.len() > 10 * 1024 * 1024 {
        return Err(AppError::BadRequest("IMAGE_TOO_LARGE: max 10 MB".into()));
    }
    let mime = mime_or(&req.mime_type, &req.content_base64, "image/jpeg");
    Ok(Json(analyze_image_bytes(&config, &mime, &bytes, req.note.as_deref().unwrap_or("")).await))
}

#[derive(Deserialize)]
pub struct TranscribeRequest {
    pub audio_base64: String,
    pub mime_type: Option<String>,
}

/// POST /api/v1/intake/transcribe — server-side speech-to-text for recorded
/// voice notes (the PWA uses live browser dictation when it is available).
pub async fn transcribe(
    State((_pool, config)): St,
    Json(req): Json<TranscribeRequest>,
) -> Result<Json<Value>, AppError> {
    let gemini = GeminiClient::new(&config);
    if !gemini.is_live() {
        return Err(AppError::AiService(
            "Server transcription needs GEMINI_API_KEY. Use live dictation (Chrome/Edge) or type the report.".into(),
        ));
    }
    let bytes = decode_b64(&req.audio_base64)?;
    let mime = mime_or(&req.mime_type, &req.audio_base64, "audio/webm");
    let mime = mime.split(';').next().unwrap_or("audio/webm").to_string();
    let prompt = "Transcribe this maintenance problem voice note. It may be English, Hindi or Hinglish. \
Return ONLY JSON: {\"transcript\": string (verbatim, Hinglish in Latin script), \"english\": string (English translation), \"language\": string}";
    let v = gemini
        .generate_json(prompt, Some((&mime, &bytes)))
        .await
        .map_err(AppError::AiService)?;
    Ok(Json(json!({
        "provider": "google_gemini",
        "transcript": v["transcript"],
        "english": v["english"],
        "language": v["language"],
    })))
}

// ---------------------------------------------------------------------------
// Intake: report + automated pipeline
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct ReportRequest {
    pub description: String,
    pub location_text: Option<String>,
    pub asset_text: Option<String>,
    pub urgency: Option<String>,
    pub photo_base64: Option<String>,
    pub photo_mime: Option<String>,
    pub photo_analysis: Option<Value>,
    pub voice_transcript: Option<String>,
}

/// Run understand -> context -> decision -> policy (as SYSTEM) -> task for an
/// incident, reporting each step. Never fails: problems are returned as steps.
pub async fn run_pipeline(pool: &DbPool, config: &Arc<Config>, id: &str) -> Vec<Value> {
    use crate::http::handlers::{context, decision, policy, understanding};
    let mut steps = vec![];
    let st = || State((pool.clone(), config.clone()));

    match understanding::understand_incident(st(), Path(id.to_string())).await {
        Ok(Json(u)) => steps.push(json!({"step": "understanding", "ok": true, "provider": u.model_provider,
            "category": u.category_candidate, "issue": u.issue_candidate, "language": u.language})),
        Err(e) => {
            steps.push(json!({"step": "understanding", "ok": false, "detail": e.to_string()}));
            return steps;
        }
    }
    match context::build_context(st(), Path(id.to_string())).await {
        Ok(_) => steps.push(json!({"step": "context", "ok": true})),
        Err(e) => {
            steps.push(json!({"step": "context", "ok": false, "detail": e.to_string()}));
            return steps;
        }
    }
    match decision::evaluate_decision(st(), Path(id.to_string())).await {
        Ok(Json(d)) => steps.push(json!({"step": "decision", "ok": true,
            "priority": d.recommendation.recommended_priority, "routing": d.recommendation.recommended_routing,
            "escalation": d.recommendation.escalation_level, "reasoning": d.recommendation.reasoning})),
        Err(e) => {
            steps.push(json!({"step": "decision", "ok": false, "detail": e.to_string()}));
            return steps;
        }
    }
    let policy_result = match policy::run_policy_evaluation(pool, id, "SYSTEM".into(), "SYSTEM".into()).await {
        Ok(p) => {
            steps.push(json!({"step": "policy", "ok": true, "result": p.result, "matched_rules": p.matched_rules,
                "required_authority": p.required_authority}));
            p.result
        }
        Err(e) => {
            steps.push(json!({"step": "policy", "ok": false, "detail": e.to_string()}));
            return steps;
        }
    };
    if policy_result == "ALLOW" || policy_result == "REQUIRES_APPROVAL" {
        let req = CreateTaskRequest { title: None, description: None };
        match TaskWorkflowService::create_task_for_incident(pool, id, req, "SYSTEM", "SYSTEM").await {
            Ok(t) => steps.push(json!({"step": "task", "ok": true, "task_id": t.id, "status": t.status})),
            Err(e) => steps.push(json!({"step": "task", "ok": false, "detail": e.to_string()})),
        }
    } else {
        steps.push(json!({"step": "task", "ok": false, "detail": format!(
            "Policy result {} needs an authorized human before a task can be created", policy_result)}));
    }
    steps
}

/// POST /api/v1/intake/report
pub async fn submit_report(
    State((pool, config)): St,
    headers: HeaderMap,
    Json(req): Json<ReportRequest>,
) -> Result<Json<Value>, AppError> {
    let (actor_id, _role) = resolve_request_actor(&pool, &config, &headers, "reporter-teacher").await?;
    let description = req.description.trim();
    let transcript = req.voice_transcript.as_deref().map(str::trim).filter(|s| !s.is_empty());
    if description.is_empty() && transcript.is_none() && req.photo_base64.is_none() {
        return Err(AppError::BadRequest("Describe the problem, record a voice note or attach a photo".into()));
    }

    // Photo: decode + analyse (if the client did not already) before composing the signal.
    let mut photo: Option<(Vec<u8>, String, Value)> = None;
    if let Some(b64) = req.photo_base64.as_deref().filter(|s| !s.is_empty()) {
        let bytes = decode_b64(b64)?;
        if bytes.len() > 10 * 1024 * 1024 {
            return Err(AppError::BadRequest("IMAGE_TOO_LARGE: max 10 MB".into()));
        }
        let mime = mime_or(&req.photo_mime, b64, "image/jpeg");
        let analysis = match &req.photo_analysis {
            Some(a) if a.get("provider").is_some() => a.clone(),
            _ => analyze_image_bytes(&config, &mime, &bytes, description).await,
        };
        photo = Some((bytes, mime, analysis));
    }

    let mut parts: Vec<String> = vec![];
    if !description.is_empty() {
        parts.push(description.to_string());
    } else if let Some(t) = transcript {
        parts.push(t.to_string());
    }
    if let Some(t) = transcript.filter(|t| *t != description) {
        if !description.is_empty() {
            parts.push(format!("Voice note: {}", t));
        }
    }
    if let Some(loc) = req.location_text.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(format!("Location: {}", loc));
    }
    if let Some(a) = req.asset_text.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(format!("Asset: {}", a));
    }
    if let Some((_, _, a)) = &photo {
        if let Some(d) = a["description"].as_str().filter(|s| !s.is_empty()) {
            parts.push(format!("Photo shows: {}", d));
        }
        if let Some(t) = a["detected_text"].as_str().filter(|s| !s.is_empty()) {
            parts.push(format!("Text in photo: {}", t));
        }
    }
    if let Some(u) = req.urgency.as_deref().filter(|s| !s.is_empty()) {
        if u.eq_ignore_ascii_case("HIGH") || u.eq_ignore_ascii_case("URGENT") {
            parts.push("Reporter marked this urgent".to_string());
        }
    }
    let raw_signal = parts.join(". ");

    let id = format!("OP-{}", rand::thread_rng().gen_range(100000..999999));
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO incidents (id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, 'reported', ?, ?)",
    )
    .bind(&id)
    .bind(&raw_signal)
    .bind(&actor_id)
    .bind(req.location_text.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.asset_text.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(&now)
    .bind(&now)
    .execute(&pool)
    .await?;
    log_audit_event(&pool, "INCIDENT_CREATED", "incident", &id, &actor_id, json!({
        "action": "REPORT_INCIDENT", "channel": "pwa_intake", "raw_signal": raw_signal,
        "has_photo": photo.is_some(), "has_voice": transcript.is_some(),
    }))
    .await?;

    let mut attachment = Value::Null;
    if let Some((bytes, mime, analysis)) = photo {
        let att_id = format!("ATT-{}", &uuid::Uuid::new_v4().simple().to_string()[..8].to_uppercase());
        let ext = if mime.contains("png") { "png" } else if mime.contains("webp") { "webp" } else { "jpg" };
        let storage = LocalEvidenceStorage::new(&config.uploads_dir);
        let sref = storage.store_file(&id, "intake", &att_id, &format!("report.{}", ext), &bytes).await?;
        sqlx::query("INSERT INTO incident_attachments (id, incident_id, kind, storage_reference, mime_type, analysis, created_at) VALUES (?, ?, 'PHOTO', ?, ?, ?, ?)")
            .bind(&att_id).bind(&id).bind(&sref).bind(&mime)
            .bind(analysis.to_string()).bind(&now)
            .execute(&pool).await?;
        attachment = json!({"id": att_id, "url": signed_file_url("attachment", &att_id), "analysis": analysis});
    }

    let steps = run_pipeline(&pool, &config, &id).await;
    info!(incident_id = %id, steps = steps.len(), "Report submitted and pipeline executed");

    // OpsPilot AI makes the dispatch call (or flags it for a human).
    let ai_dispatch = match crate::workflow::autopilot::auto_dispatch(&pool, &id).await {
        Ok(decision_id) => decision_id,
        Err(e) => {
            warn!(error = %e, incident_id = %id, "AI dispatch failed");
            String::new()
        }
    };

    lc::notify(&pool, &actor_id, "Report received",
        &format!("Your report {} was received and triaged. You'll be notified when a technician is assigned.", id),
        "INCIDENT_RECEIVED", "incident", &id).await;
    let bundle = incident_bundle(&pool, &id).await?;
    let decision: Option<(String, String, String)> = sqlx::query_as(
        "SELECT kind, outcome, summary FROM ai_decisions WHERE id = ?",
    ).bind(&ai_dispatch).fetch_optional(&pool).await?;
    Ok(Json(json!({
        "incident_id": id, "pipeline": steps, "attachment": attachment, "tracking": bundle,
        "ai_decision": decision.map(|d| json!({"kind": d.0, "outcome": d.1, "summary": d.2})),
    })))
}

// ---------------------------------------------------------------------------
// Shared incident view
// ---------------------------------------------------------------------------

fn parse_list(s: &str) -> Value {
    serde_json::from_str::<Value>(s).unwrap_or(json!([]))
}

/// Everything any role needs to see about one incident's lifecycle.
pub async fn incident_bundle(pool: &DbPool, id: &str) -> Result<Value, AppError> {
    let inc: (String, String, Option<String>, Option<String>, Option<String>, String, String, String) = sqlx::query_as(
        "SELECT id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at FROM incidents WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Incident {} not found", id)))?;

    let und: Option<(Option<String>, Option<String>, String, String, String, f64, Option<String>)> = sqlx::query_as(
        "SELECT category_candidate, issue_candidate, summary, model_provider, language, confidence, CASE WHEN json_valid(asset_candidate) THEN json_extract(asset_candidate, '$.candidate_id') END FROM incident_understandings WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
    )
    .bind(id).fetch_optional(pool).await?;
    let dec: Option<(String, String, String, String, f64)> = sqlx::query_as(
        "SELECT recommended_priority, recommended_routing, escalation_level, reasoning, confidence FROM incident_decisions WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
    )
    .bind(id).fetch_optional(pool).await?;
    let pol: Option<(String, String, String)> = sqlx::query_as(
        "SELECT result, matched_rules, required_authority FROM incident_policy_evaluations WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
    )
    .bind(id).fetch_optional(pool).await?;
    let task: Option<(String, String, Option<String>, Option<String>, Option<String>, String, String)> = sqlx::query_as(
        "SELECT id, status, assigned_to, started_at, completed_at, title, updated_at FROM tasks WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
    )
    .bind(id).fetch_optional(pool).await?;

    let attachments: Vec<(String, String, String, String)> = sqlx::query_as(
        "SELECT id, kind, analysis, created_at FROM incident_attachments WHERE incident_id = ? ORDER BY created_at",
    )
    .bind(id).fetch_all(pool).await?;

    let mut task_json = Value::Null;
    let mut field_json = Value::Null;
    let mut evidence_json = vec![];
    let mut verification_json = Value::Null;
    if let Some((tid, tstatus, assigned, started, completed, title, updated)) = &task {
        let tech_name = match assigned { Some(a) => Some(lc::display_name(pool, a).await), None => None };
        task_json = json!({"id": tid, "status": tstatus, "assigned_to": assigned, "technician_name": tech_name,
            "started_at": started, "completed_at": completed, "title": title, "updated_at": updated});
        let field: Option<(String, Option<String>, Option<String>, Option<String>)> = sqlx::query_as(
            "SELECT technician_id, eta_at, eta_note, accepted_at FROM task_field_status WHERE task_id = ?",
        )
        .bind(tid).fetch_optional(pool).await?;
        if let Some((tech, eta, note, acc)) = field {
            field_json = json!({"technician_id": tech, "eta_at": eta, "eta_note": note, "accepted_at": acc});
        }
        let evs: Vec<(String, String, String, String, String, String)> = sqlx::query_as(
            "SELECT id, evidence_type, mime_type, submitted_by, submitted_at, metadata FROM evidence WHERE task_id = ? ORDER BY submitted_at",
        )
        .bind(tid).fetch_all(pool).await?;
        for (eid, etype, mime, by, at, meta) in evs {
            let an: Option<(String, String, String, String, String, f64)> = sqlx::query_as(
                "SELECT model_provider, observations, completion_cues, risk_cues, contradictions, confidence FROM evidence_analyses WHERE evidence_id = ? ORDER BY created_at DESC LIMIT 1",
            )
            .bind(&eid).fetch_optional(pool).await?;
            let meta_v: Value = serde_json::from_str(&meta).unwrap_or(json!({}));
            evidence_json.push(json!({
                "id": eid, "type": etype, "submitted_by": by, "submitted_at": at,
                "url": if mime.starts_with("image/") { Some(signed_file_url("evidence", &eid)) } else { None },
                "note": meta_v.get("note_text").or_else(|| meta_v.get("note")).cloned(),
                "analysis": an.map(|a| json!({"provider": a.0, "observations": parse_list(&a.1),
                    "completion_cues": parse_list(&a.2), "risk_cues": parse_list(&a.3),
                    "contradictions": parse_list(&a.4), "confidence": a.5})),
            }));
        }
        let ver: Option<(String, String, Option<String>)> = sqlx::query_as(
            "SELECT result, verifier_id, comments FROM verifications WHERE task_id = ? ORDER BY rowid DESC LIMIT 1",
        )
        .bind(tid).fetch_optional(pool).await?;
        if let Some((r, v, c)) = ver {
            verification_json = json!({"result": r, "verifier_id": v, "comments": c});
        }
    }

    let category = und.as_ref().and_then(|u| u.0.clone()).unwrap_or_else(|| "GENERAL_FACILITIES".into());
    let asset_cand = und.as_ref().and_then(|u| u.6.clone());
    let recurrence: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM resolution_memory WHERE incident_id != ? AND ((asset_id IS NOT NULL AND asset_id = ?) OR (location_id IS NOT NULL AND location_id = ?))",
    )
    .bind(id).bind(asset_cand.clone().unwrap_or_default()).bind(inc.3.clone().unwrap_or_default())
    .fetch_one(pool).await.unwrap_or(0);

    let (stage, label) = stage_of(&inc.5, task.as_ref().map(|t| t.1.as_str()), pol.as_ref().map(|p| p.0.as_str()), und.is_some());
    let reporter_name = match &inc.2 { Some(r) => Some(lc::display_name(pool, r).await), None => None };

    Ok(json!({
        "id": inc.0, "raw_signal": inc.1, "reporter_id": inc.2, "reporter_name": reporter_name,
        "location": inc.3, "asset": inc.4, "status": inc.5, "created_at": inc.6, "updated_at": inc.7,
        "stage": stage, "stage_label": label,
        "understanding": und.as_ref().map(|u| json!({"category": u.0, "issue": u.1, "summary": u.2, "provider": u.3, "language": u.4, "confidence": u.5, "asset_candidate": u.6})),
        "decision": dec.map(|d| json!({"priority": d.0, "routing": d.1, "escalation": d.2, "reasoning": d.3, "confidence": d.4})),
        "policy": pol.map(|p| json!({"result": p.0, "matched_rules": parse_list(&p.1), "required_authority": p.2})),
        "task": task_json, "field": field_json, "evidence": evidence_json, "verification": verification_json,
        "attachments": attachments.into_iter().map(|(aid, kind, an, at)| json!({
            "id": aid, "kind": kind, "url": signed_file_url("attachment", &aid),
            "analysis": serde_json::from_str::<Value>(&an).unwrap_or(json!({})), "created_at": at})).collect::<Vec<_>>(),
        "category": category, "recurrence_count": recurrence,
    }))
}

fn stage_of(incident_status: &str, task_status: Option<&str>, policy: Option<&str>, understood: bool) -> (&'static str, &'static str) {
    if matches!(incident_status, "resolved" | "closed") || task_status == Some("verified") {
        return ("RESOLVED", "Resolved & verified");
    }
    match task_status {
        Some("awaiting_verification") => ("AWAITING_VERIFICATION", "Fix submitted, being verified"),
        Some("in_progress") => ("IN_PROGRESS", "Technician working on it"),
        Some("accepted") => ("ACCEPTED", "Technician accepted, on the way"),
        Some("assigned") => ("DISPATCHED", "Sent to technician"),
        Some("open") | Some("pending_approval") => ("TRIAGED", "Triaged, waiting for dispatch"),
        Some(_) => ("TRIAGED", "Triaged"),
        None => match policy {
            Some("ESCALATE") => ("ESCALATED", "Safety escalation, waiting for authorized dispatch"),
            Some(_) => ("TRIAGED", "Triaged, waiting for dispatch"),
            None if understood => ("RECEIVED", "Received, analysing"),
            None => ("RECEIVED", "Received"),
        },
    }
}

// ---------------------------------------------------------------------------
// Operations board + dispatch (Admin / Triage manager / Supervisor)
// ---------------------------------------------------------------------------

/// GET /api/v1/operations/board
pub async fn operations_board(State((pool, config)): St, headers: HeaderMap) -> Result<Json<Value>, AppError> {
    let (_actor, role) = resolve_request_actor(&pool, &config, &headers, "supervisor-01").await?;
    lc::require_authority(&role, ActorAuthority::Supervisor, "view the operations board")?;

    let ids: Vec<(String,)> = sqlx::query_as("SELECT id FROM incidents ORDER BY created_at DESC LIMIT 150")
        .fetch_all(&pool).await?;
    let (mut needs, mut active, mut verify, mut done) = (vec![], vec![], vec![], vec![]);
    for (id,) in ids {
        let b = incident_bundle(&pool, &id).await?;
        match b["stage"].as_str().unwrap_or("") {
            "RECEIVED" | "TRIAGED" | "ESCALATED" => {
                let mut b = b;
                let techs = lc::ranked_technicians(&pool, b["category"].as_str()).await?;
                b["suggested_technicians"] = json!(techs.into_iter().take(4).collect::<Vec<_>>());
                needs.push(b)
            }
            "DISPATCHED" | "ACCEPTED" | "IN_PROGRESS" => active.push(b),
            "AWAITING_VERIFICATION" => verify.push(b),
            "RESOLVED" => if done.len() < 15 { done.push(b) },
            _ => {}
        }
    }
    let decisions = crate::workflow::autopilot::list_decisions(&pool, 60).await?;
    let attach = |items: &mut Vec<Value>| {
        for it in items.iter_mut() {
            let id = it["id"].as_str().unwrap_or("").to_string();
            let mine: Vec<&Value> = decisions.iter().filter(|d| d["incident_id"] == id.as_str()).collect();
            it["ai_decisions"] = json!(mine);
        }
    };
    attach(&mut needs);
    attach(&mut active);
    attach(&mut verify);
    let needs_human = decisions.iter().filter(|d| d["needs_human"] == true && d["resolved_at"].is_null()).count();
    let auto_handled = decisions.iter().filter(|d| d["needs_human"] == false).count();
    Ok(Json(json!({
        "needs_dispatch": needs, "in_field": active, "awaiting_verification": verify, "recently_resolved": done,
        "ai_decisions": decisions, "ai_stats": {"needs_human": needs_human, "handled_by_ai": auto_handled},
        "learning": lc::insights(&pool).await?,
    })))
}

/// GET /api/v1/technicians?category=HVAC
pub async fn list_technicians(
    State((pool, _config)): St,
    axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Result<Json<Value>, AppError> {
    let techs = lc::ranked_technicians(&pool, q.get("category").map(String::as_str)).await?;
    Ok(Json(json!(techs)))
}

#[derive(Deserialize)]
pub struct DispatchRequest {
    pub technician_id: String,
    pub note: Option<String>,
}

/// POST /api/v1/dispatch/:incident_id — approve (if needed) and assign to a technician.
pub async fn dispatch_incident(
    State((pool, config)): St,
    Path(incident_id): Path<String>,
    headers: HeaderMap,
    Json(req): Json<DispatchRequest>,
) -> Result<Json<Value>, AppError> {
    let (actor_id, role) = resolve_request_actor(&pool, &config, &headers, "supervisor-01").await?;
    lc::require_authority(&role, ActorAuthority::Supervisor, "dispatch work")?;

    let mut task_id: Option<String> = sqlx::query_scalar("SELECT id FROM tasks WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1")
        .bind(&incident_id).fetch_optional(&pool).await?;

    if task_id.is_none() {
        let has_policy: Option<String> = sqlx::query_scalar(
            "SELECT result FROM incident_policy_evaluations WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
        ).bind(&incident_id).fetch_optional(&pool).await?;
        if has_policy.is_none() {
            run_pipeline(&pool, &config, &incident_id).await;
            task_id = sqlx::query_scalar("SELECT id FROM tasks WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1")
                .bind(&incident_id).fetch_optional(&pool).await?;
        }
    }

    if task_id.is_none() {
        task_id = Some(authorize_and_create_task(&pool, &incident_id, &actor_id, &role).await?);
    }
    let task_id = task_id.unwrap();

    let status: String = sqlx::query_scalar("SELECT status FROM tasks WHERE id = ?").bind(&task_id).fetch_one(&pool).await?;
    if status == "pending_approval" {
        TaskWorkflowService::approve_task(&pool, &task_id, ApproveTaskRequest { comments: req.note.clone() }, &actor_id, &role).await?;
    }
    if !matches!(status.as_str(), "pending_approval" | "open" | "assigned") {
        return Err(AppError::Conflict(format!("INVALID_TASK_STATE: task is already '{}'", status)));
    }
    let task = TaskWorkflowService::assign_task(&pool, &task_id, AssignTaskRequest { assignee_id: Some(req.technician_id.clone()) }, &actor_id, &role).await?;

    let tech_name = lc::display_name(&pool, &req.technician_id).await;
    crate::workflow::autopilot::notify_dispatch(&pool, &incident_id, &task_id, &req.technician_id, false).await;
    crate::workflow::autopilot::resolve_open(&pool, &incident_id, Some("DISPATCH"), &actor_id, "dispatched by human").await;
    Ok(Json(json!({"task": task, "technician_name": tech_name})))
}

/// An authorized human takes responsibility for an incident the policy engine
/// would not auto-task (safety escalation / clarification). Recorded as a new
/// policy evaluation with its own rule id and an audit event.
async fn authorize_and_create_task(pool: &DbPool, incident_id: &str, actor_id: &str, role: &str) -> Result<String, AppError> {
    let prev: Option<(String, String, String)> = sqlx::query_as(
        "SELECT result, decision_id, context_id FROM incident_policy_evaluations WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
    ).bind(incident_id).fetch_optional(pool).await?;
    let (prev_result, decision_id, context_id) = prev.ok_or_else(|| AppError::UnprocessableEntity(
        "PIPELINE_INCOMPLETE: the AI pipeline has not finished for this incident".into()))?;

    let min = if prev_result == "ESCALATE" { ActorAuthority::FacilitiesManager } else { ActorAuthority::Supervisor };
    lc::require_authority(role, min, &format!("authorize dispatch of a {} incident", prev_result))?;

    let eval_id = format!("pol-eval-{}", &uuid::Uuid::new_v4().to_string()[..8]);
    let trace = json!([{
        "rule_id": "HUMAN-AUTH-001",
        "description": "Authorized human accepted responsibility for an escalated incident",
        "condition": "actor_authority >= required_authority",
        "observed": format!("{} ({}) authorized dispatch after policy result {}", actor_id, role, prev_result),
        "matched": true, "effect": "REQUIRES_APPROVAL",
        "required_authority": lc::authority(role).to_string(),
    }]);
    sqlx::query(r#"INSERT INTO incident_policy_evaluations (
            id, incident_id, decision_id, context_id, policy_version, result,
            permitted_actions, blocked_actions, required_authority, matched_rules,
            rule_trace, conflict_details, created_at
        ) VALUES (?, ?, ?, ?, 'POL-CAMPUSOPS-v1.0+human', 'REQUIRES_APPROVAL', ?, '[]', ?, ?, ?, NULL, ?)"#)
        .bind(&eval_id).bind(incident_id).bind(&decision_id).bind(&context_id)
        .bind(json!(["VIEW_INCIDENT", "CREATE_TASK", "ASSIGN_TASK"]).to_string())
        .bind(lc::authority(role).to_string())
        .bind(json!(["HUMAN-AUTH-001"]).to_string())
        .bind(trace.to_string())
        .bind(Utc::now().to_rfc3339())
        .execute(pool).await?;
    log_audit_event(pool, "ESCALATION_AUTHORIZED", "incident", incident_id, actor_id, json!({
        "evaluation_id": eval_id, "previous_result": prev_result, "authorized_role": role,
    })).await?;

    let t = TaskWorkflowService::create_task_for_incident(pool, incident_id, CreateTaskRequest { title: None, description: None }, actor_id, role).await?;
    Ok(t.id)
}

// ---------------------------------------------------------------------------
// Technician & reporter views
// ---------------------------------------------------------------------------

/// GET /api/v1/technician/jobs
pub async fn technician_jobs(State((pool, config)): St, headers: HeaderMap) -> Result<Json<Value>, AppError> {
    let (actor_id, role) = resolve_request_actor(&pool, &config, &headers, "tech-hvac-01").await?;
    let all = lc::authority(&role) >= ActorAuthority::FacilitiesManager;
    let rows: Vec<(String,)> = if all {
        sqlx::query_as("SELECT DISTINCT incident_id FROM tasks WHERE assigned_to IS NOT NULL ORDER BY updated_at DESC LIMIT 60")
            .fetch_all(&pool).await?
    } else {
        sqlx::query_as("SELECT DISTINCT incident_id FROM tasks WHERE assigned_to = ? ORDER BY updated_at DESC LIMIT 60")
            .bind(&actor_id).fetch_all(&pool).await?
    };
    let mut jobs = vec![];
    for (iid,) in rows {
        let mut b = incident_bundle(&pool, &iid).await?;
        let cat = b["category"].as_str().unwrap_or("GENERAL_FACILITIES").to_string();
        let asset = b["understanding"]["asset_candidate"].as_str().map(str::to_string);
        b["similar_fixes"] = json!(lc::similar_fixes(&pool, &cat, asset.as_deref(), &iid).await);
        jobs.push(b);
    }
    Ok(Json(json!({"technician_id": actor_id, "technician_name": lc::display_name(&pool, &actor_id).await, "jobs": jobs})))
}

/// GET /api/v1/reporter/incidents
pub async fn reporter_incidents(State((pool, config)): St, headers: HeaderMap) -> Result<Json<Value>, AppError> {
    let (actor_id, _role) = resolve_request_actor(&pool, &config, &headers, "reporter-teacher").await?;
    let rows: Vec<(String,)> = sqlx::query_as("SELECT id FROM incidents WHERE reporter_id = ? ORDER BY created_at DESC LIMIT 50")
        .bind(&actor_id).fetch_all(&pool).await?;
    let mut out = vec![];
    for (id,) in rows {
        out.push(incident_bundle(&pool, &id).await?);
    }
    Ok(Json(json!({"reporter_id": actor_id, "incidents": out})))
}

/// GET /api/v1/learning/insights
pub async fn learning_insights(State((pool, _config)): St) -> Result<Json<Value>, AppError> {
    Ok(Json(lc::insights(&pool).await?))
}

// ---------------------------------------------------------------------------
// Files (photos). URLs carry an HMAC signature so <img> tags work without
// exposing photos to anyone who guesses an id.
// ---------------------------------------------------------------------------

async fn serve(config: &Config, sref: &str, mime: &str) -> Result<Response, AppError> {
    let bytes = LocalEvidenceStorage::new(&config.uploads_dir).read_file(sref).await?;
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::CACHE_CONTROL, "private, max-age=3600")
        .body(Body::from(bytes))
        .map_err(|e| AppError::Internal(e.to_string()))
}

/// GET /api/v1/files/attachment/:id
pub async fn attachment_file(
    State((pool, config)): St,
    Path(id): Path<String>,
    axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Result<Response, AppError> {
    check_sig("attachment", &id, q.get("sig"))?;
    let row: (String, String) = sqlx::query_as("SELECT storage_reference, mime_type FROM incident_attachments WHERE id = ?")
        .bind(&id).fetch_optional(&pool).await?
        .ok_or_else(|| AppError::NotFound("Attachment not found".into()))?;
    serve(&config, &row.0, &row.1).await
}

/// GET /api/v1/files/evidence/:id
pub async fn evidence_file(
    State((pool, config)): St,
    Path(id): Path<String>,
    axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Result<Response, AppError> {
    check_sig("evidence", &id, q.get("sig"))?;
    let row: (String, String) = sqlx::query_as("SELECT storage_reference, mime_type FROM evidence WHERE id = ?")
        .bind(&id).fetch_optional(&pool).await?
        .ok_or_else(|| AppError::NotFound("Evidence not found".into()))?;
    serve(&config, &row.0, &row.1).await
}

fn file_signing_key() -> &'static Vec<u8> {
    static KEY: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    KEY.get_or_init(|| match std::env::var("FILE_SIGNING_SECRET") {
        Ok(k) if k.len() >= 16 => k.into_bytes(),
        _ => {
            warn!("FILE_SIGNING_SECRET not set; using a per-process random key (photo links reset on restart)");
            (0..32).map(|_| rand::thread_rng().gen::<u8>()).collect()
        }
    })
}

fn file_sig(kind: &str, id: &str) -> String {
    use hmac::{Hmac, Mac};
    let mut mac = Hmac::<sha2::Sha256>::new_from_slice(file_signing_key()).expect("hmac key");
    mac.update(format!("{}:{}", kind, id).as_bytes());
    hex::encode(&mac.finalize().into_bytes()[..16])
}

pub fn signed_file_url(kind: &str, id: &str) -> String {
    format!("/api/v1/files/{}/{}?sig={}", kind, id, file_sig(kind, id))
}

fn check_sig(kind: &str, id: &str, sig: Option<&String>) -> Result<(), AppError> {
    use hmac::{Hmac, Mac};
    let provided = sig.and_then(|s| hex::decode(s).ok()).ok_or_else(|| AppError::Forbidden("Missing or invalid file signature".into()))?;
    let mut mac = Hmac::<sha2::Sha256>::new_from_slice(file_signing_key()).expect("hmac key");
    mac.update(format!("{}:{}", kind, id).as_bytes());
    let full = mac.finalize().into_bytes();
    // constant-time compare of the truncated tag
    if provided.len() == 16 && provided.iter().zip(&full[..16]).fold(0u8, |acc, (a, b)| acc | (a ^ b)) == 0 {
        Ok(())
    } else {
        Err(AppError::Forbidden("Invalid file signature".into()))
    }
}

// ---------------------------------------------------------------------------
// AI decisions (admin oversight) and report management
// ---------------------------------------------------------------------------

/// GET /api/v1/ai/decisions
pub async fn ai_decisions(State((pool, config)): St, headers: HeaderMap) -> Result<Json<Value>, AppError> {
    let (_actor, role) = resolve_request_actor(&pool, &config, &headers, "supervisor-01").await?;
    lc::require_authority(&role, ActorAuthority::Supervisor, "view AI decisions")?;
    Ok(Json(json!(crate::workflow::autopilot::list_decisions(&pool, 200).await?)))
}

#[derive(Deserialize)]
pub struct OverrideRequest {
    pub reason: String,
}

/// POST /api/v1/ai/decisions/:id/override
pub async fn override_ai_decision(
    State((pool, config)): St,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(req): Json<OverrideRequest>,
) -> Result<Json<Value>, AppError> {
    let (actor, role) = resolve_request_actor(&pool, &config, &headers, "supervisor-01").await?;
    Ok(Json(crate::workflow::autopilot::override_decision(&pool, &config, &id, &actor, &role, &req.reason).await?))
}

/// GET /api/v1/admin/incidents — every report, for cleanup.
pub async fn admin_list_incidents(State((pool, config)): St, headers: HeaderMap) -> Result<Json<Value>, AppError> {
    let (_actor, role) = resolve_request_actor(&pool, &config, &headers, "supervisor-01").await?;
    lc::require_authority(&role, ActorAuthority::EmergencyManager, "manage reports")?;
    let rows: Vec<(String, String, Option<String>, String, String, Option<String>)> = sqlx::query_as(
        r#"SELECT i.id, i.raw_signal, i.reporter_id, i.status, i.created_at,
                  (SELECT t.status FROM tasks t WHERE t.incident_id = i.id ORDER BY t.created_at DESC LIMIT 1)
           FROM incidents i ORDER BY i.created_at DESC LIMIT 500"#,
    )
    .fetch_all(&pool)
    .await?;
    let now = Utc::now();
    let mut out = vec![];
    for (id, sig, rep, status, created, task_status) in rows {
        let age_days = chrono::DateTime::parse_from_rfc3339(&created)
            .map(|c| (now - c.with_timezone(&Utc)).num_hours() as f64 / 24.0)
            .unwrap_or(0.0);
        let reporter_name = match &rep { Some(r) => Some(lc::display_name(&pool, r).await), None => None };
        out.push(json!({"id": id, "raw_signal": sig, "reporter_id": rep, "reporter_name": reporter_name,
            "status": status, "task_status": task_status, "created_at": created, "age_days": age_days}));
    }
    Ok(Json(json!(out)))
}

#[derive(Deserialize)]
pub struct DeleteReportsRequest {
    pub incident_ids: Vec<String>,
    pub reason: String,
}

/// POST /api/v1/admin/incidents/delete — permanently delete reports (admin only).
pub async fn admin_delete_incidents(
    State((pool, config)): St,
    headers: HeaderMap,
    Json(req): Json<DeleteReportsRequest>,
) -> Result<Json<Value>, AppError> {
    let (actor, role) = resolve_request_actor(&pool, &config, &headers, "supervisor-01").await?;
    lc::require_authority(&role, ActorAuthority::EmergencyManager, "delete reports")?;
    let reason = req.reason.trim();
    if reason.len() < 3 {
        return Err(AppError::BadRequest("Give a reason for deleting these reports".into()));
    }
    if req.incident_ids.is_empty() || req.incident_ids.len() > 500 {
        return Err(AppError::BadRequest("Select between 1 and 500 reports".into()));
    }
    let deleted = delete_incidents(&pool, &config, &req.incident_ids, &actor, reason).await?;
    Ok(Json(json!({"deleted": deleted})))
}

/// Remove incidents and everything that hangs off them. The audit trail keeps
/// an INCIDENT_DELETED record (who, when, why) for accountability.
pub async fn delete_incidents(pool: &DbPool, config: &Config, ids: &[String], actor: &str, reason: &str) -> Result<Vec<String>, AppError> {
    // Discover every table with an incident_id / task_id column.
    let tables: Vec<(String,)> = sqlx::query_as("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")
        .fetch_all(pool)
        .await?;
    let mut by_incident = vec![];
    let mut by_task = vec![];
    for (t,) in &tables {
        if t == "incidents" || t == "audit_events" || t == "tasks" {
            continue;
        }
        let cols: Vec<(String,)> = sqlx::query_as(&format!("SELECT name FROM pragma_table_info('{}')", t.replace('\'', "")))
            .fetch_all(pool)
            .await?;
        if cols.iter().any(|(c,)| c == "incident_id") {
            by_incident.push(t.clone());
        } else if cols.iter().any(|(c,)| c == "task_id") {
            by_task.push(t.clone());
        }
    }

    let mut deleted = vec![];
    for id in ids {
        let exists: Option<String> = sqlx::query_scalar("SELECT id FROM incidents WHERE id = ?").bind(id).fetch_optional(pool).await?;
        if exists.is_none() {
            continue;
        }
        let task_ids: Vec<(String,)> = sqlx::query_as("SELECT id FROM tasks WHERE incident_id = ?").bind(id).fetch_all(pool).await?;
        let mut tx = pool.begin().await?;
        for (tid,) in &task_ids {
            for t in &by_task {
                sqlx::query(&format!("DELETE FROM \"{}\" WHERE task_id = ?", t)).bind(tid).execute(&mut *tx).await?;
            }
            sqlx::query("DELETE FROM notifications WHERE reference_entity_id = ?").bind(tid).execute(&mut *tx).await?;
        }
        for t in &by_incident {
            sqlx::query(&format!("DELETE FROM \"{}\" WHERE incident_id = ?", t)).bind(id).execute(&mut *tx).await?;
        }
        sqlx::query("DELETE FROM notifications WHERE reference_entity_id = ?").bind(id).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM tasks WHERE incident_id = ?").bind(id).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM incidents WHERE id = ?").bind(id).execute(&mut *tx).await?;
        tx.commit().await?;
        let _ = tokio::fs::remove_dir_all(std::path::Path::new(&config.uploads_dir).join(id)).await;
        log_audit_event(pool, "INCIDENT_DELETED", "incident", id, actor, json!({"reason": reason})).await?;
        deleted.push(id.clone());
    }
    info!(count = deleted.len(), actor = %actor, "Deleted reports");
    Ok(deleted)
}
