use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;

use opspilot_api::{
    config::Config,
    db::init_db,
    http::create_router,
};

async fn setup_pilot_test_app() -> (axum::Router, opspilot_api::db::DbPool, String, String, String, String) {
    let db_name = format!("file:test_p30_{}?mode=memory&cache=shared", uuid::Uuid::new_v4());
    let pool = init_db(&db_name).await.expect("Failed to init DB");
    let mut config = Config::from_env();
    config.database_url = db_name.clone();
    let router = create_router(pool.clone(), Arc::new(config));

    let now = chrono::Utc::now();
    let exp = now + chrono::Duration::hours(24);

    // 1. Reporter
    sqlx::query("INSERT INTO users (id, name, role, team, scope, is_active, created_at) VALUES (?, ?, ?, ?, ?, 1, ?)")
        .bind("reporter-ananya").bind("Prof. Ananya Sharma").bind("REPORTER").bind("Academic Dept").bind("Block B").bind(now.to_rfc3339())
        .execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO user_sessions (token, user_id, role, tenant_id, expires_at) VALUES (?, ?, ?, ?, ?)")
        .bind("sess-ananya").bind("reporter-ananya").bind("REPORTER").bind("default_org").bind(exp.to_rfc3339())
        .execute(&pool).await.unwrap();

    // 2. Manager
    sqlx::query("INSERT INTO users (id, name, role, team, scope, is_active, created_at) VALUES (?, ?, ?, ?, ?, 1, ?)")
        .bind("manager-sarah").bind("Sarah Jenkins").bind("TRIAGE_MANAGER").bind("Facility Ops").bind("Main Campus").bind(now.to_rfc3339())
        .execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO user_sessions (token, user_id, role, tenant_id, expires_at) VALUES (?, ?, ?, ?, ?)")
        .bind("sess-sarah").bind("manager-sarah").bind("TRIAGE_MANAGER").bind("default_org").bind(exp.to_rfc3339())
        .execute(&pool).await.unwrap();

    // 3. Technician
    sqlx::query("INSERT INTO users (id, name, role, team, scope, is_active, created_at) VALUES (?, ?, ?, ?, ?, 1, ?)")
        .bind("technician-dave").bind("Dave Miller").bind("TECHNICIAN").bind("HVAC Team").bind("Block B").bind(now.to_rfc3339())
        .execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO user_sessions (token, user_id, role, tenant_id, expires_at) VALUES (?, ?, ?, ?, ?)")
        .bind("sess-dave").bind("technician-dave").bind("TECHNICIAN").bind("default_org").bind(exp.to_rfc3339())
        .execute(&pool).await.unwrap();

    // 4. Supervisor
    sqlx::query("INSERT INTO users (id, name, role, team, scope, is_active, created_at) VALUES (?, ?, ?, ?, ?, 1, ?)")
        .bind("supervisor-ravi").bind("Ravi Kumar").bind("SUPERVISOR").bind("HVAC Operations").bind("Main Campus").bind(now.to_rfc3339())
        .execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO user_sessions (token, user_id, role, tenant_id, expires_at) VALUES (?, ?, ?, ?, ?)")
        .bind("sess-ravi").bind("supervisor-ravi").bind("SUPERVISOR").bind("default_org").bind(exp.to_rfc3339())
        .execute(&pool).await.unwrap();

    (router, pool, "sess-ananya".to_string(), "sess-sarah".to_string(), "sess-dave".to_string(), "sess-ravi".to_string())
}

#[tokio::test]
async fn test_phase30_end_to_end_pilot_lifecycle() {
    let (app, pool, tok_ananya, tok_sarah, tok_dave, tok_ravi) = setup_pilot_test_app().await;

    // STEP 1: Reporter submits issue
    let incident_payload = json!({
        "raw_signal": "Water leaking near AC-204 in Block B",
        "location_id": "Block B / Room 204",
        "asset_id": "AC-204",
        "urgency": "HIGH",
        "category": "HVAC"
    });

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/incidents")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {}", tok_ananya))
        .body(Body::from(incident_payload.to_string()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let inc_json: Value = serde_json::from_slice(&body).unwrap();
    let incident_id = inc_json["id"].as_str().unwrap().to_string();

    // STEP 2: Manager creates task & dispatches technician
    let _ = app.clone().oneshot(Request::builder().method("POST").uri(format!("/api/v1/incidents/{}/understand", incident_id)).body(Body::empty()).unwrap()).await.unwrap();
    let _ = app.clone().oneshot(Request::builder().method("POST").uri(format!("/api/v1/incidents/{}/context", incident_id)).header("x-actor-id", "manager-sarah").header("x-actor-authority", "SUPERVISOR").body(Body::empty()).unwrap()).await.unwrap();
    let _ = app.clone().oneshot(Request::builder().method("POST").uri(format!("/api/v1/incidents/{}/decision", incident_id)).header("x-actor-id", "manager-sarah").header("x-actor-authority", "SUPERVISOR").body(Body::empty()).unwrap()).await.unwrap();
    let _ = app.clone().oneshot(Request::builder().method("POST").uri(format!("/api/v1/incidents/{}/policy-evaluation", incident_id)).header("x-actor-id", "manager-sarah").header("x-actor-authority", "SUPERVISOR").body(Body::empty()).unwrap()).await.unwrap();

    let task_req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/incidents/{}/task", incident_id))
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {}", tok_sarah))
        .header("x-actor-id", "manager-sarah")
        .header("x-actor-authority", "SUPERVISOR")
        .body(Body::from(json!({ "title": "AC-204 Drain Line Flush" }).to_string()))
        .unwrap();
    let resp = app.clone().oneshot(task_req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let task_json: Value = serde_json::from_slice(&body).unwrap();
    let task_id = task_json["id"].as_str().unwrap().to_string();

    // Manager approves & assigns
    let _ = app.clone().oneshot(Request::builder().method("POST").uri(format!("/api/v1/tasks/{}/approve", task_id)).header("authorization", format!("Bearer {}", tok_sarah)).header("x-actor-id", "manager-sarah").header("x-actor-authority", "SUPERVISOR").body(Body::empty()).unwrap()).await.unwrap();
    let _ = app.clone().oneshot(Request::builder().method("POST").uri(format!("/api/v1/tasks/{}/assign", task_id)).header("content-type", "application/json").header("authorization", format!("Bearer {}", tok_sarah)).header("x-actor-id", "manager-sarah").header("x-actor-authority", "SUPERVISOR").body(Body::from(json!({ "assignee_id": "technician-dave" }).to_string())).unwrap()).await.unwrap();

    // STEP 3: Technician accepts task
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/tasks/{}/accept", task_id))
        .header("authorization", format!("Bearer {}", tok_dave))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // STEP 4: Technician starts task
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/tasks/{}/start", task_id))
        .header("authorization", format!("Bearer {}", tok_dave))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // STEP 5: Technician uploads evidence photo with SHA-256
    let ev_payload = json!({
        "evidence_type": "AFTER_PHOTO",
        "file_name": "cleared_drain_pan.jpg",
        "content_base64": "aGVsbG8gd29ybGQ=" // "hello world"
    });
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/tasks/{}/evidence", task_id))
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {}", tok_dave))
        .body(Body::from(ev_payload.to_string()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // STEP 6: Supervisor verifies & approves outcome closure
    let verify_payload = json!({
        "rationale": "Inspected drain pan. All criteria met.",
        "checklist_status": "complete"
    });
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/outcome/{}/approve", incident_id))
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {}", tok_ravi))
        .header("x-actor-id", "supervisor-ravi")
        .header("x-actor-role", "SUPERVISOR")
        .body(Body::from(verify_payload.to_string()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // STEP 7: Verify incident status is RESOLVED or CLOSED
    let req = Request::builder()
        .uri(format!("/api/v1/incidents/{}", incident_id))
        .header("authorization", format!("Bearer {}", tok_ananya))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let inc_check: Value = serde_json::from_slice(&body).unwrap();
    let st = inc_check["status"].as_str().unwrap().to_uppercase();
    assert!(st == "RESOLVED" || st == "CLOSED");

    // STEP 8: Verify operational audit events recorded
    let event_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_events WHERE resource_id = ? OR details LIKE ?")
        .bind(&incident_id)
        .bind(format!("%{}%", incident_id))
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(event_count >= 2);
}

#[tokio::test]
async fn test_phase30_security_rejections_and_failure_paths() {
    let (app, _pool, tok_ananya, _tok_sarah, tok_dave, _tok_ravi) = setup_pilot_test_app().await;

    // 1. Reporter attempting to access Admin endpoint -> 403 Forbidden
    let req = Request::builder()
        .uri("/api/v1/admin/integrations")
        .header("authorization", format!("Bearer {}", tok_ananya))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // 2. Technician attempting outcome closure -> 403 Forbidden
    let verify_payload = json!({
        "rationale": "Technician attempting closure"
    });
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/outcome/inc-999/approve")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {}", tok_dave))
        .header("x-actor-id", "technician-dave")
        .header("x-actor-role", "TECHNICIAN")
        .body(Body::from(verify_payload.to_string()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // 3. Invalid session token -> 401 or 403 Unauthorized/Forbidden
    let req = Request::builder()
        .uri("/api/v1/admin/integrations")
        .header("authorization", "Bearer sess-invalid-expired")
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert!(resp.status() == StatusCode::UNAUTHORIZED || resp.status() == StatusCode::FORBIDDEN);
}
