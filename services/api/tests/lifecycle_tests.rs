//! End-to-end role lifecycle:
//! reporter intake (photo) -> automated pipeline -> admin dispatch ->
//! technician accept + ETA -> reporter sees ETA -> proof photo -> verify ->
//! resolution memory (learning) -> next dispatch ranking uses it.

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use opspilot_api::config::Config;
use opspilot_api::db::{init_db, DbPool};
use opspilot_api::http::create_router;
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;

// 1x1 PNG
const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

async fn call(pool: &DbPool, cfg: &Arc<Config>, method: &str, uri: &str, tok: Option<&str>, body: Option<Value>) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(uri).header("content-type", "application/json");
    if let Some(t) = tok {
        req = req.header("authorization", format!("Bearer {}", t));
    }
    let res = create_router(pool.clone(), cfg.clone())
        .oneshot(req.body(Body::from(body.map(|b| b.to_string()).unwrap_or_default())).unwrap())
        .await
        .unwrap();
    let st = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX).await.unwrap();
    (st, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

async fn login(pool: &DbPool, cfg: &Arc<Config>, email: &str, role: &str, pin: &str) -> String {
    let (st, v) = call(pool, cfg, "POST", "/api/v1/auth/role-verify", None, Some(json!({"email": email, "role": role, "pin": pin}))).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    v["session_token"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn test_full_role_lifecycle_with_learning() {
    let dir = std::env::temp_dir().join(format!("opspilot-lc-{}", uuid::Uuid::new_v4()));
    std::env::set_var("UPLOADS_DIR", &dir);
    let cfg = Arc::new(Config::from_env());
    let pool = init_db("sqlite::memory:").await.unwrap();

    let rep = login(&pool, &cfg, "asha@college.test", "REPORTER", "1847").await;
    let adm = login(&pool, &cfg, "meera@college.test", "ADMIN", "9064").await;
    let tech = login(&pool, &cfg, "ravi@college.test", "TECHNICIAN", "2639").await;

    // Reporter intake with photo -> automated pipeline creates a task.
    let (st, r) = call(&pool, &cfg, "POST", "/api/v1/intake/report", Some(&rep), Some(json!({
        "description": "Room 204 ka AC leak kar raha hai, paani gir raha hai",
        "location_text": "Science Block B, Room 204",
        "photo_base64": format!("data:image/png;base64,{}", PNG),
    }))).await;
    assert_eq!(st, StatusCode::OK, "{r}");
    let inc = r["incident_id"].as_str().unwrap().to_string();
    // OpsPilot AI dispatched it by itself.
    assert_eq!(r["tracking"]["stage"], "DISPATCHED", "{r}");
    assert_eq!(r["ai_decision"]["outcome"], "ASSIGNED", "{r}");
    assert!(r["pipeline"].as_array().unwrap().iter().all(|s| s["ok"] == true), "{r}");
    let att_url = r["attachment"]["url"].as_str().unwrap().to_string();
    let (st, _) = call(&pool, &cfg, "GET", &att_url, None, None).await;
    assert_eq!(st, StatusCode::OK);

    // Reporters and technicians cannot see the operations board.
    let (st, _) = call(&pool, &cfg, "GET", "/api/v1/operations/board", Some(&rep), None).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, board) = call(&pool, &cfg, "GET", "/api/v1/operations/board", Some(&adm), None).await;
    assert_eq!(st, StatusCode::OK);
    assert!(board["in_field"].as_array().unwrap().iter().any(|i| i["id"] == inc.as_str()), "AI-dispatched job should be in the field");
    assert!(board["ai_decisions"].as_array().unwrap().iter().any(|d| d["incident_id"] == inc.as_str() && d["kind"] == "DISPATCH"));

    // Admin can still reassign the AI's choice.
    let (st, d) = call(&pool, &cfg, "POST", &format!("/api/v1/dispatch/{inc}"), Some(&adm), Some(json!({"technician_id": "ravi"}))).await;
    assert_eq!(st, StatusCode::OK, "{d}");
    let task = d["task"]["id"].as_str().unwrap().to_string();
    assert_eq!(d["task"]["status"], "assigned");

    // Technician sees the job and accepts with an ETA.
    let (_, jobs) = call(&pool, &cfg, "GET", "/api/v1/technician/jobs", Some(&tech), None).await;
    assert!(jobs["jobs"].as_array().unwrap().iter().any(|j| j["id"] == inc.as_str()), "{jobs}");
    let (st, _) = call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{task}/accept"), Some(&tech), Some(json!({"eta_minutes": 30, "eta_note": "Bringing pump"}))).await;
    assert_eq!(st, StatusCode::OK);

    // Reporter sees technician + ETA.
    let (_, mine) = call(&pool, &cfg, "GET", "/api/v1/reporter/incidents", Some(&rep), None).await;
    let me = mine["incidents"].as_array().unwrap().iter().find(|i| i["id"] == inc.as_str()).unwrap().clone();
    assert_eq!(me["stage"], "ACCEPTED");
    assert_eq!(me["task"]["assigned_to"], "ravi");
    assert!(me["field"]["eta_at"].as_str().is_some());
    assert_eq!(me["field"]["eta_note"], "Bringing pump");

    // Work, proof photo, complete.
    call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{task}/start"), Some(&tech), None).await;
    let (st, ev) = call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{task}/evidence"), Some(&tech), Some(json!({"evidence_type": "PHOTO", "file_name": "proof.png", "content_base64": PNG}))).await;
    assert_eq!(st, StatusCode::OK, "{ev}");
    call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{task}/evidence"), Some(&tech), Some(json!({"evidence_type": "NOTE", "notes": "Cleared drain, area dry"}))).await;
    let (st, _) = call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{task}/complete"), Some(&tech), None).await;
    assert_eq!(st, StatusCode::OK);

    // Technician cannot verify; admin can.
    let (st, _) = call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{task}/verify"), Some(&tech), Some(json!({}))).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (_, chk) = call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{task}/verification"), Some(&adm), None).await;
    assert_eq!(chk["result"], "READY_FOR_APPROVAL", "{chk}");
    let (st, v) = call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{task}/verify"), Some(&adm), Some(json!({"comments": "ok"}))).await;
    assert_eq!(st, StatusCode::OK, "{v}");

    // Reporter sees resolution with proof; note is readable.
    let (_, mine) = call(&pool, &cfg, "GET", "/api/v1/reporter/incidents", Some(&rep), None).await;
    let me = mine["incidents"].as_array().unwrap().iter().find(|i| i["id"] == inc.as_str()).unwrap().clone();
    assert_eq!(me["stage"], "RESOLVED");
    assert!(me["evidence"].as_array().unwrap().iter().any(|e| e["url"].is_string()));
    assert!(me["evidence"].as_array().unwrap().iter().any(|e| e["note"] == "Cleared drain, area dry"));

    // Learning: the cycle is stored and changes the next ranking.
    let (_, ins) = call(&pool, &cfg, "GET", "/api/v1/learning/insights", Some(&adm), None).await;
    assert_eq!(ins["total_learned_cycles"], 1, "{ins}");
    let (_, techs) = call(&pool, &cfg, "GET", "/api/v1/technicians?category=HVAC", Some(&adm), None).await;
    let ravi = techs.as_array().unwrap().iter().find(|t| t["id"] == "ravi").unwrap();
    assert_eq!(ravi["category_completed"], 1, "{ravi}");

    // A rework-flagged proof is caught.
    let (_, r2) = call(&pool, &cfg, "POST", "/api/v1/intake/report", Some(&rep), Some(json!({"description": "AC in room 204 dripping again"}))).await;
    let inc2 = r2["incident_id"].as_str().unwrap().to_string();
    let (_, d2) = call(&pool, &cfg, "POST", &format!("/api/v1/dispatch/{inc2}"), Some(&adm), Some(json!({"technician_id": "ravi"}))).await;
    let t2 = d2["task"]["id"].as_str().unwrap().to_string();
    call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{t2}/accept"), Some(&tech), Some(json!({"eta_minutes": 15}))).await;
    call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{t2}/start"), Some(&tech), None).await;
    call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{t2}/evidence"), Some(&tech), Some(json!({"evidence_type": "PHOTO", "content_base64": PNG}))).await;
    call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{t2}/evidence"), Some(&tech), Some(json!({"evidence_type": "NOTE", "notes": "Replaced tray but it is still leaking"}))).await;
    call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{t2}/complete"), Some(&tech), None).await;
    let (_, chk2) = call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{t2}/verification"), Some(&adm), None).await;
    assert_eq!(chk2["result"], "REWORK_REQUIRED", "{chk2}");

    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn test_escalated_incident_needs_authorized_dispatch() {
    let cfg = Arc::new(Config::from_env());
    let pool = init_db("sqlite::memory:").await.unwrap();
    let rep = login(&pool, &cfg, "kiran@college.test", "REPORTER", "1847").await;
    let sup = login(&pool, &cfg, "sam@college.test", "SUPERVISOR", "7385").await;
    let adm = login(&pool, &cfg, "meera@college.test", "ADMIN", "9064").await;

    let (_, r) = call(&pool, &cfg, "POST", "/api/v1/intake/report", Some(&rep), Some(json!({
        "description": "Sparks and smoke coming from the socket near the back door of Block B"
    }))).await;
    let inc = r["incident_id"].as_str().unwrap().to_string();
    assert_eq!(r["tracking"]["stage"], "ESCALATED", "{r}");

    // Supervisor authority is below the facilities-manager level the safety rule requires.
    let (st, _) = call(&pool, &cfg, "POST", &format!("/api/v1/dispatch/{inc}"), Some(&sup), Some(json!({"technician_id": "tech-elec-01"}))).await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    let (st, d) = call(&pool, &cfg, "POST", &format!("/api/v1/dispatch/{inc}"), Some(&adm), Some(json!({"technician_id": "tech-elec-01"}))).await;
    assert_eq!(st, StatusCode::OK, "{d}");
    assert_eq!(d["task"]["status"], "assigned");
}

#[tokio::test]
async fn test_context_safety_signing_and_override() {
    let dir = std::env::temp_dir().join(format!("opspilot-lc2-{}", uuid::Uuid::new_v4()));
    std::env::set_var("UPLOADS_DIR", &dir);
    let cfg = Arc::new(Config::from_env());
    let pool = init_db("sqlite::memory:").await.unwrap();
    let rep = login(&pool, &cfg, "nisha@college.test", "REPORTER", "1847").await;
    let sup = login(&pool, &cfg, "sam@college.test", "SUPERVISOR", "7385").await;
    let adm = login(&pool, &cfg, "meera@college.test", "ADMIN", "9064").await;
    let tech = login(&pool, &cfg, "ravi@college.test", "TECHNICIAN", "2639").await;

    // A location that is not in the knowledge base no longer blocks automation.
    let (_, r) = call(&pool, &cfg, "POST", "/api/v1/intake/report", Some(&rep), Some(json!({
        "description": "Tap in the washroom keeps running, water on the floor",
        "location_text": "Library, Ground floor washroom",
    }))).await;
    let task_step = r["pipeline"].as_array().unwrap().iter().find(|s| s["step"] == "task").unwrap().clone();
    assert_eq!(task_step["ok"], true, "{r}");
    let inc = r["incident_id"].as_str().unwrap().to_string();
    let (_, ctx) = call(&pool, &cfg, "GET", &format!("/api/v1/incidents/{inc}/context"), Some(&adm), None).await;
    let ents = ctx["resolved_entities"].as_array().unwrap();
    assert!(ents.iter().any(|e| e["match_type"] == "reported"), "{ctx}");
    assert!(!ents.iter().any(|e| e["name"] == "Room 204"), "must not invent Room 204: {ctx}");

    // Known location resolves from the knowledge base, with its SOP.
    let (_, r204) = call(&pool, &cfg, "POST", "/api/v1/intake/report", Some(&rep), Some(json!({
        "description": "AC leaking onto desks", "location_text": "Room 204"}))).await;
    let i204 = r204["incident_id"].as_str().unwrap().to_string();
    let (_, c204) = call(&pool, &cfg, "GET", &format!("/api/v1/incidents/{i204}/context"), Some(&adm), None).await;
    assert!(c204["resolved_entities"].as_array().unwrap().iter().any(|e| e["entity_id"] == "okf:location:room-204"), "{c204}");
    assert!(c204["procedures"].as_array().unwrap().iter().any(|p| p["sop_id"] == "okf:procedure:ac-leakage"), "{c204}");

    // Trapped people in a lift is a safety escalation.
    let (_, lift) = call(&pool, &cfg, "POST", "/api/v1/intake/report", Some(&rep), Some(json!({
        "description": "Lift in admin block stuck between floors, people inside"}))).await;
    assert_eq!(lift["tracking"]["stage"], "ESCALATED", "{lift}");

    // Photo links require a valid signature.
    let (_, rp) = call(&pool, &cfg, "POST", "/api/v1/intake/report", Some(&rep), Some(json!({
        "description": "Broken chair", "location_text": "Room 204", "photo_base64": PNG}))).await;
    let url = rp["attachment"]["url"].as_str().unwrap().to_string();
    assert_eq!(call(&pool, &cfg, "GET", &url, None, None).await.0, StatusCode::OK);
    let unsigned = url.split('?').next().unwrap().to_string();
    assert_eq!(call(&pool, &cfg, "GET", &unsigned, None, None).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call(&pool, &cfg, "GET", &format!("{unsigned}?sig=00"), None, None).await.0, StatusCode::FORBIDDEN);

    // Override of an automated rejection: supervisor refused, admin allowed, audited.
    let (_, d) = call(&pool, &cfg, "POST", &format!("/api/v1/dispatch/{i204}"), Some(&adm), Some(json!({"technician_id": "ravi"}))).await;
    let t = d["task"]["id"].as_str().unwrap().to_string();
    call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{t}/accept"), Some(&tech), Some(json!({"eta_minutes": 10}))).await;
    call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{t}/start"), Some(&tech), None).await;
    call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{t}/evidence"), Some(&tech), Some(json!({"evidence_type": "PHOTO", "content_base64": PNG}))).await;
    call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{t}/evidence"), Some(&tech), Some(json!({"evidence_type": "NOTE", "notes": "Drain cleared but it is still leaking a bit"}))).await;
    call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{t}/complete"), Some(&tech), None).await;
    let (st, _) = call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{t}/verify"), Some(&adm), Some(json!({}))).await;
    assert_eq!(st, StatusCode::CONFLICT, "automated rejection must block a plain verify");
    let (st, _) = call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{t}/verify"), Some(&sup), Some(json!({"override_reason": "Checked on site, dry"}))).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, v) = call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{t}/verify"), Some(&adm), Some(json!({"override_reason": "Inspected on site: unit dry after 30 min"}))).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["status"], "verified");
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_events WHERE event_type = 'VERIFICATION_OVERRIDE' AND resource_id = ?")
        .bind(&t).fetch_one(&pool).await.unwrap();
    assert_eq!(n, 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn test_ai_autopilot_override_and_report_deletion() {
    let dir = std::env::temp_dir().join(format!("opspilot-lc3-{}", uuid::Uuid::new_v4()));
    std::env::set_var("UPLOADS_DIR", &dir);
    let cfg = Arc::new(Config::from_env());
    let pool = init_db("sqlite::memory:").await.unwrap();
    let tech = login(&pool, &cfg, "ravi@college.test", "TECHNICIAN", "2639").await;
    let rep = login(&pool, &cfg, "asha@college.test", "REPORTER", "1847").await;
    let sup = login(&pool, &cfg, "sam@college.test", "SUPERVISOR", "7385").await;
    let tri = login(&pool, &cfg, "tara@college.test", "TRIAGE_MANAGER", "4512").await;
    let adm = login(&pool, &cfg, "meera@college.test", "ADMIN", "9064").await;

    // AI dispatches by itself.
    let (_, r) = call(&pool, &cfg, "POST", "/api/v1/intake/report", Some(&rep), Some(json!({
        "description": "AC leaking water onto desks", "location_text": "Room 204"}))).await;
    let inc = r["incident_id"].as_str().unwrap().to_string();
    assert_eq!(r["ai_decision"]["kind"], "DISPATCH", "{r}");
    assert_eq!(r["ai_decision"]["outcome"], "ASSIGNED", "{r}");
    let task = r["tracking"]["task"]["id"].as_str().unwrap().to_string();
    let assignee = r["tracking"]["task"]["assigned_to"].as_str().unwrap().to_string();
    if assignee != "ravi" {
        call(&pool, &cfg, "POST", &format!("/api/v1/dispatch/{inc}"), Some(&adm), Some(json!({"technician_id": "ravi"}))).await;
    }

    // Safety reports are never auto-dispatched; the AI asks a human.
    let (_, s) = call(&pool, &cfg, "POST", "/api/v1/intake/report", Some(&rep), Some(json!({
        "description": "Sparks and smoke from the switchboard", "location_text": "Lab 2"}))).await;
    assert_eq!(s["ai_decision"]["outcome"], "NEEDS_HUMAN", "{s}");

    // Technician's own note says it is not fixed -> AI sends it back.
    call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{task}/accept"), Some(&tech), Some(json!({"eta_minutes": 10}))).await;
    call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{task}/start"), Some(&tech), None).await;
    call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{task}/evidence"), Some(&tech), Some(json!({"evidence_type": "PHOTO", "content_base64": PNG}))).await;
    call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{task}/evidence"), Some(&tech), Some(json!({"evidence_type": "NOTE", "notes": "Replaced tray but it is still leaking"}))).await;
    let (_, c) = call(&pool, &cfg, "POST", &format!("/api/v1/tasks/{task}/complete"), Some(&tech), None).await;
    assert_eq!(c["status"], "in_progress", "AI should have sent it back: {c}");

    let (_, ds) = call(&pool, &cfg, "GET", "/api/v1/ai/decisions", Some(&adm), None).await;
    let rework = ds.as_array().unwrap().iter()
        .find(|d| d["incident_id"] == inc.as_str() && d["kind"] == "VERIFY").unwrap().clone();
    assert_eq!(rework["outcome"], "REWORK", "{rework}");
    assert_eq!(rework["can_override"], true);
    let did = rework["id"].as_str().unwrap().to_string();

    // Supervisor cannot override; admin can (with a reason).
    let (st, _) = call(&pool, &cfg, "POST", &format!("/api/v1/ai/decisions/{did}/override"), Some(&sup), Some(json!({"reason": "Looks fine to me"}))).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = call(&pool, &cfg, "POST", &format!("/api/v1/ai/decisions/{did}/override"), Some(&adm), Some(json!({"reason": "no"}))).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (st, o) = call(&pool, &cfg, "POST", &format!("/api/v1/ai/decisions/{did}/override"), Some(&adm), Some(json!({"reason": "Inspected on site, unit is dry"}))).await;
    assert_eq!(st, StatusCode::OK, "{o}");
    assert_eq!(o["task"]["status"], "verified");
    let (_, i) = call(&pool, &cfg, "GET", &format!("/api/v1/incidents/{inc}"), Some(&adm), None).await;
    assert_eq!(i["status"], "resolved");

    // Only admins can list/delete reports; deletion removes data, audit remains.
    let (st, _) = call(&pool, &cfg, "GET", "/api/v1/admin/incidents", Some(&tri), None).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = call(&pool, &cfg, "POST", "/api/v1/admin/incidents/delete", Some(&tri), Some(json!({"incident_ids": [inc], "reason": "old"}))).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, del) = call(&pool, &cfg, "POST", "/api/v1/admin/incidents/delete", Some(&adm), Some(json!({"incident_ids": [inc], "reason": "test data"}))).await;
    assert_eq!(st, StatusCode::OK, "{del}");
    assert_eq!(del["deleted"].as_array().unwrap().len(), 1);
    let (st, _) = call(&pool, &cfg, "GET", &format!("/api/v1/incidents/{inc}"), Some(&adm), None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    for table in ["tasks", "evidence", "ai_decisions", "resolution_memory", "incident_understandings"] {
        let n: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) FROM {table} WHERE incident_id = ?")).bind(&inc).fetch_one(&pool).await.unwrap();
        assert_eq!(n, 0, "{table} still has rows");
    }
    let audit: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_events WHERE resource_id = ? AND event_type = 'INCIDENT_DELETED'")
        .bind(&inc).fetch_one(&pool).await.unwrap();
    assert_eq!(audit, 1);
    let _ = std::fs::remove_dir_all(dir);
}
