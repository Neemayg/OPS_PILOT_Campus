use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use opspilot_api::config::Config;
use opspilot_api::db::init_db;
use opspilot_api::http::create_router;
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;

async fn setup_test_app() -> axum::Router {
    let mut config = Config::from_env();
    config.auth_mode = "demo".to_string();
    let config = Arc::new(config);
    let pool = init_db("sqlite::memory:").await.unwrap();

    let now = chrono::Utc::now().to_rfc3339();

    // Seed canonical test users
    let users = vec![
        ("reporter-teacher", "Prof. Ananya Sharma", "REPORTER", "Academic Dept"),
        ("manager-sarah", "Sarah Jenkins", "TRIAGE_MANAGER", "Facility Ops"),
        ("technician-dave", "Dave Miller", "TECHNICIAN", "HVAC Team"),
        ("supervisor-ravi", "Ravi Kumar", "SUPERVISOR", "HVAC Operations"),
        ("admin-principal", "Principal Admin", "ADMIN", "IT Infrastructure"),
    ];

    for (id, name, role, scope) in users {
        let _ = sqlx::query(
            "INSERT OR REPLACE INTO users (id, name, role, team, scope, is_active, created_at) VALUES (?, ?, ?, ?, ?, 1, ?)"
        )
        .bind(id).bind(name).bind(role).bind(role).bind(scope).bind(&now)
        .execute(&pool).await;
    }

    create_router(pool, config)
}

#[tokio::test]
async fn test_phase28_auth_session_validation_and_logout() {
    let app = setup_test_app().await;

    // 1. Login as Manager
    let login_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/login")
                .header("content-type", "application/json")
                .body(Body::from(json!({ "username_or_email": "manager-sarah", "role_preference": "TRIAGE_MANAGER" }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(login_res.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(login_res.into_body(), usize::MAX).await.unwrap();
    let login_data: Value = serde_json::from_slice(&body_bytes).unwrap();

    let token = login_data["session_token"].as_str().unwrap();

    // 2. Validate session via /api/v1/auth/me
    let me_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v1/auth/me")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(me_res.status(), StatusCode::OK);
    let me_bytes = axum::body::to_bytes(me_res.into_body(), usize::MAX).await.unwrap();
    let me_data: Value = serde_json::from_slice(&me_bytes).unwrap();
    assert_eq!(me_data["id"], "manager-sarah");
    assert_eq!(me_data["role"], "TRIAGE_MANAGER");

    // 3. Logout invalidates session
    let logout_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/logout")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(logout_res.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_phase28_role_authorization_rejection() {
    let app = setup_test_app().await;

    // Reporter attempting to execute Supervisor outcome closure must be rejected with FORBIDDEN
    let close_res = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/outcome/inc-999/approve")
                .header("content-type", "application/json")
                .header("x-actor-id", "reporter-teacher")
                .header("x-actor-role", "REPORTER")
                .body(Body::from(json!({ "rationale": "Reporter attempting closure" }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(close_res.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_phase28_full_production_workflow() {
    let app = setup_test_app().await;

    // 1. Reporter submits issue
    let incident_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/incidents")
                .header("content-type", "application/json")
                .body(Body::from(json!({
                    "raw_signal": "Water leaking rapidly near AC-204 in Block B Science Building",
                    "reporter_id": "reporter-teacher",
                    "location_id": "LOC-ROOM-204",
                    "asset_id": "AC-204"
                }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(incident_res.status(), StatusCode::OK);
    let inc_bytes = axum::body::to_bytes(incident_res.into_body(), usize::MAX).await.unwrap();
    let inc_json: Value = serde_json::from_slice(&inc_bytes).unwrap();
    let incident_id = inc_json["id"].as_str().unwrap().to_string();

    // 2. Manager triages incident
    let _ = app.clone().oneshot(Request::builder().method("POST").uri(format!("/api/v1/incidents/{}/understand", incident_id)).body(Body::empty()).unwrap()).await.unwrap();
    let _ = app.clone().oneshot(Request::builder().method("POST").uri(format!("/api/v1/incidents/{}/context", incident_id)).header("x-actor-id", "supervisor-ravi").header("x-actor-authority", "SUPERVISOR").body(Body::empty()).unwrap()).await.unwrap();
    let _ = app.clone().oneshot(Request::builder().method("POST").uri(format!("/api/v1/incidents/{}/decision", incident_id)).header("x-actor-id", "supervisor-ravi").header("x-actor-authority", "SUPERVISOR").body(Body::empty()).unwrap()).await.unwrap();
    let _ = app.clone().oneshot(Request::builder().method("POST").uri(format!("/api/v1/incidents/{}/policy-evaluation", incident_id)).header("x-actor-id", "supervisor-ravi").header("x-actor-authority", "SUPERVISOR").body(Body::empty()).unwrap()).await.unwrap();

    // 3. Manager creates task & dispatches technician
    let task_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/incidents/{}/task", incident_id))
                .header("content-type", "application/json")
                .header("x-actor-id", "supervisor-ravi")
                .header("x-actor-authority", "SUPERVISOR")
                .body(Body::from(json!({ "title": "AC-204 Drain Flush & Safety Inspection" }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(task_res.status(), StatusCode::OK);
    let task_bytes = axum::body::to_bytes(task_res.into_body(), usize::MAX).await.unwrap();
    let task_json: Value = serde_json::from_slice(&task_bytes).unwrap();
    let task_id = task_json["id"].as_str().unwrap().to_string();

    // Approve & Assign
    let _ = app.clone().oneshot(Request::builder().method("POST").uri(format!("/api/v1/tasks/{}/approve", task_id)).header("x-actor-id", "supervisor-ravi").header("x-actor-authority", "SUPERVISOR").body(Body::empty()).unwrap()).await.unwrap();
    let _ = app.clone().oneshot(Request::builder().method("POST").uri(format!("/api/v1/tasks/{}/assign", task_id)).header("content-type", "application/json").header("x-actor-id", "supervisor-ravi").header("x-actor-authority", "SUPERVISOR").body(Body::from(json!({ "assignee_id": "technician-dave" }).to_string())).unwrap()).await.unwrap();

    // 4. Technician starts task & uploads evidence
    let start_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/tasks/{}/start", task_id))
                .header("x-actor-id", "technician-dave")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(start_res.status(), StatusCode::OK);

    let ev_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/tasks/{}/evidence", task_id))
                .header("content-type", "application/json")
                .body(Body::from(json!({
                    "task_id": task_id,
                    "evidence_type": "PHOTO",
                    "file_path": "/storage/evidence/drain_clear.png",
                    "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
                    "metadata": { "step": "Clear Blockage", "moisture_ppm": 11.2 }
                }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(ev_res.status(), StatusCode::OK);

    // 5. Technician completes task
    let comp_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/tasks/{}/complete", task_id))
                .header("x-actor-id", "technician-dave")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(comp_res.status(), StatusCode::OK);

    // 6. Supervisor approves verification & closes incident
    let close_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/outcome/{}/approve", incident_id))
                .header("content-type", "application/json")
                .header("x-actor-id", "supervisor-ravi")
                .header("x-actor-role", "SUPERVISOR")
                .body(Body::from(json!({ "rationale": "Outcome verified by supervisor." }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(close_res.status(), StatusCode::OK);

    // 7. Check audit timeline
    let timeline_res = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(format!("/api/v1/operational-events/{}/timeline", incident_id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(timeline_res.status(), StatusCode::OK);
}
