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

    // Seed test users across canonical roles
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
async fn test_auth_login_me_logout_flow() {
    let app = setup_test_app().await;

    // 1. Login as Reporter
    let login_payload = json!({
        "username_or_email": "reporter-teacher",
        "role_preference": "REPORTER"
    });

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/login")
                .header("content-type", "application/json")
                .body(Body::from(login_payload.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let login_res: Value = serde_json::from_slice(&body_bytes).unwrap();

    let token = login_res["session_token"].as_str().unwrap();
    assert!(token.starts_with("sess-"));
    assert_eq!(login_res["user"]["role"], "REPORTER");

    // 2. Fetch /api/v1/auth/me with Bearer token
    let me_response = app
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

    assert_eq!(me_response.status(), StatusCode::OK);
    let me_bytes = axum::body::to_bytes(me_response.into_body(), usize::MAX).await.unwrap();
    let user_res: Value = serde_json::from_slice(&me_bytes).unwrap();

    assert_eq!(user_res["id"], "reporter-teacher");
    assert_eq!(user_res["role"], "REPORTER");

    // 3. Logout
    let logout_response = app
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

    assert_eq!(logout_response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_notifications_lifecycle() {
    let app = setup_test_app().await;

    // List notifications for default user
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v1/notifications")
                .header("authorization", "Bearer sess-technician-token")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let notifs: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(notifs.is_array());
    assert!(!notifs.as_array().unwrap().is_empty());

    // Mark all read
    let read_all_res = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/notifications/read-all")
                .header("authorization", "Bearer sess-technician-token")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(read_all_res.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_end_to_end_operational_workflow() {
    let app = setup_test_app().await;

    // 1. Reporter submits incident
    let incident_payload = json!({
        "raw_signal": "Water is leaking from the AC unit in Block B, Room 204",
        "reporter_id": "reporter-teacher",
        "asset_id": "AC-204",
        "location_id": "LOC-ROOM-204"
    });

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/incidents")
                .header("content-type", "application/json")
                .body(Body::from(incident_payload.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(res.into_body(), usize::MAX).await.unwrap();
    let inc: Value = serde_json::from_slice(&body_bytes).unwrap();
    let incident_id = inc["id"].as_str().unwrap().to_string();

    // 2. Manager triages incident
    let triage_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/incidents/{}/understand", incident_id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(triage_res.status(), StatusCode::OK);

    // 2b. Context, Decision & Policy Evaluation
    let _ = app.clone().oneshot(Request::builder().method("POST").uri(format!("/api/v1/incidents/{}/context", incident_id)).header("x-actor-id", "supervisor-ravi").header("x-actor-authority", "SUPERVISOR").body(Body::empty()).unwrap()).await.unwrap();
    let _ = app.clone().oneshot(Request::builder().method("POST").uri(format!("/api/v1/incidents/{}/decision", incident_id)).header("x-actor-id", "supervisor-ravi").header("x-actor-authority", "SUPERVISOR").body(Body::empty()).unwrap()).await.unwrap();
    let _ = app.clone().oneshot(Request::builder().method("POST").uri(format!("/api/v1/incidents/{}/policy-evaluation", incident_id)).header("x-actor-id", "supervisor-ravi").header("x-actor-authority", "SUPERVISOR").body(Body::empty()).unwrap()).await.unwrap();

    // 3. Manager creates task & assigns to technician
    let task_payload = json!({
        "title": "Clear AC-204 Condensate Blockage",
        "assigned_to": "technician-dave",
        "team": "HVAC Team",
        "priority": "HIGH"
    });

    let task_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/incidents/{}/task", incident_id))
                .header("content-type", "application/json")
                .header("x-actor-id", "supervisor-ravi")
                .header("x-actor-authority", "SUPERVISOR")
                .body(Body::from(task_payload.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(task_res.status(), StatusCode::OK);
    let t_bytes = axum::body::to_bytes(task_res.into_body(), usize::MAX).await.unwrap();
    let t_json: Value = serde_json::from_slice(&t_bytes).unwrap();
    let task_id = t_json["id"].as_str().unwrap().to_string();

    // 3b. Manager / Policy approves task
    let approve_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/tasks/{}/approve", task_id))
                .header("x-actor-id", "manager-sarah")
                .header("x-actor-authority", "SUPERVISOR")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(approve_res.status(), StatusCode::OK);

    // 3c. Manager assigns task to technician-dave
    let assign_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/tasks/{}/assign", task_id))
                .header("content-type", "application/json")
                .header("x-actor-id", "manager-sarah")
                .header("x-actor-authority", "SUPERVISOR")
                .body(Body::from(json!({ "assignee_id": "technician-dave" }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(assign_res.status(), StatusCode::OK);

    // 4. Technician accepts / starts task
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

    // 5. Technician uploads evidence
    let evidence_payload = json!({
        "task_id": task_id,
        "evidence_type": "PHOTO",
        "file_path": "/storage/evidence/drain_cleaned.png",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "metadata": { "step": "Drain Flush Complete", "moisture_ppm": 12.4 }
    });

    let ev_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/tasks/{}/evidence", task_id))
                .header("content-type", "application/json")
                .body(Body::from(evidence_payload.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(ev_res.status(), StatusCode::OK);

    // 6. Technician completes task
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

    // 7. Supervisor verifies & approves outcome closure
    let verify_payload = json!({
        "rationale": "Verified photo evidence and telemetry moisture readings.",
        "user_id": "supervisor-ravi"
    });

    let close_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/outcome/{}/approve", incident_id))
                .header("content-type", "application/json")
                .body(Body::from(verify_payload.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(close_res.status(), StatusCode::OK);

    // 8. Verify audit timeline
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
    let time_bytes = axum::body::to_bytes(timeline_res.into_body(), usize::MAX).await.unwrap();
    let timeline: Value = serde_json::from_slice(&time_bytes).unwrap();
    assert!(timeline.is_array());
    assert!(!timeline.as_array().unwrap().is_empty());
}

#[tokio::test]
async fn test_equipment_integration_boundary() {
    let app = setup_test_app().await;

    let res = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v1/equipment/MCB-B14/status")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(res.into_body(), usize::MAX).await.unwrap();
    let eq: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(eq["equipment_id"], "MCB-B14");
    assert_eq!(eq["integration_state"], "CONNECTED");
    assert_eq!(eq["is_physical_confirmation_required"], true);
}
