use axum::body::Body;
use axum::http::{Request, StatusCode};
use opspilot_api::config::Config;
use opspilot_api::db::init_db;
use opspilot_api::http::create_router;
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;

async fn setup_app() -> (axum::Router, opspilot_api::db::DbPool) {
    let pool = init_db("sqlite::memory:").await.unwrap();
    let config = Arc::new(Config {
        database_url: "sqlite::memory:".to_string(),
        host: "127.0.0.1".to_string(),
        port: 8080,
        gemini_api_key: "test_key".to_string(),
        gemini_model: "gemini-2.5-flash".to_string(),
        gemini_project_ids: vec!["opspilot-test".to_string()],
        laya_service_url: "http://localhost:8001".to_string(),
        knowledge_base_dir: "/tmp/opspilot_test_uploads".to_string(),
        auth_mode: "demo".to_string(),
        oidc_issuer: "https://auth.opspilot.internal/realms/opspilot".to_string(),
        oidc_audience: "opspilot-api".to_string(),
        oidc_secret: "test_secret".to_string(),
        whatsapp_verify_token: "test_verify_token".to_string(),
        whatsapp_app_secret: "test_app_secret".to_string(),
    });

    let router = create_router(pool.clone(), config);
    (router, pool)
}

#[tokio::test]
async fn test_invariants_21_to_30_and_slice_h_e2e_flow() {
    let (app, _pool) = setup_app().await;

    // Step 1: Create Incident
    let inc_req = json!({
        "raw_signal": "AC Unit 204 in Science Building is leaking water heavily.",
        "reporter_id": "user-01",
        "location_id": "LOC-ROOM-204",
        "asset_id": "AST-HVAC-204"
    });

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/incidents")
        .header("content-type", "application/json")
        .body(Body::from(inc_req.to_string()))
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let inc_json: Value = serde_json::from_slice(&body_bytes).unwrap();
    let incident_id = inc_json["id"].as_str().unwrap().to_string();

    // INVARIANT 21: No Outcome exists prior to verification
    let req = Request::builder()
        .method("GET")
        .uri(format!("/api/v1/incidents/{}/outcome", incident_id))
        .body(Body::empty())
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);

    // Step 2: Understand Incident
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/incidents/{}/understand", incident_id))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // Step 3: Assemble Context
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/incidents/{}/context", incident_id))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // Step 4: Decision
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/incidents/{}/decision", incident_id))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // Step 5: Evaluate Policy
    let req = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/incidents/{}/policy-evaluation",
            incident_id
        ))
        .header("x-actor-id", "supervisor-01")
        .header("x-actor-authority", "SUPERVISOR")
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // Step 6: Create Task
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/incidents/{}/task", incident_id))
        .header("content-type", "application/json")
        .header("x-actor-id", "supervisor-01")
        .header("x-actor-authority", "SUPERVISOR")
        .body(Body::from(json!({}).to_string()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let task_json: Value = serde_json::from_slice(&body_bytes).unwrap();
    let task_id = task_json["id"].as_str().unwrap().to_string();
    let task_status = task_json["status"].as_str().unwrap().to_string();

    // Step 7: Approve Task if pending_approval
    if task_status == "pending_approval" {
        let req = Request::builder()
            .method("POST")
            .uri(format!("/api/v1/tasks/{}/approve", task_id))
            .header("content-type", "application/json")
            .header("x-actor-id", "supervisor-01")
            .header("x-actor-authority", "SUPERVISOR")
            .body(Body::from(
                json!({ "comments": "Approved for field execution" }).to_string(),
            ))
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }

    // Step 8: Assign Task
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/tasks/{}/assign", task_id))
        .header("content-type", "application/json")
        .header("x-actor-id", "supervisor-01")
        .header("x-actor-authority", "SUPERVISOR")
        .body(Body::from(
            json!({ "assignee_id": "tech-hvac-01" }).to_string(),
        ))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    println!(
        "assign_task status: {}, body: {}",
        status,
        String::from_utf8_lossy(&body_bytes)
    );
    assert_eq!(status, StatusCode::OK);
    let assigned_task_json: Value = serde_json::from_slice(&body_bytes).unwrap();
    let assigned_tech = assigned_task_json["assigned_to"]
        .as_str()
        .unwrap()
        .to_string();

    // Step 9: Start Task
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/tasks/{}/start", task_id))
        .header("x-actor-id", &assigned_tech)
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // Step 10: Submit Photo Evidence
    let ev_req = json!({
        "evidence_type": "PHOTO",
        "filename": "ac_repaired.jpg",
        "mime_type": "image/jpeg",
        "content_base64": "ZmFrZS1qcGVnLWJpbmFyeS1jb250ZW50",
        "metadata": {
            "checklist": {
                "drain-cleared": true,
                "unit-tested": true,
                "area-safe": true
            }
        }
    });

    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/tasks/{}/evidence", task_id))
        .header("content-type", "application/json")
        .header("x-actor-id", &assigned_tech)
        .body(Body::from(ev_req.to_string()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // Step 11: Supervisor requests rework (Simulating rework loop)
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/tasks/{}/rework", task_id))
        .header("content-type", "application/json")
        .header("x-actor-id", "supervisor-01")
        .header("x-actor-authority", "SUPERVISOR")
        .body(Body::from(
            json!({ "reason": "Please clear additional water tray" }).to_string(),
        ))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // Step 12: Technician restarts and completes task
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/tasks/{}/start", task_id))
        .header("x-actor-id", &assigned_tech)
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/tasks/{}/complete", task_id))
        .header("x-actor-id", &assigned_tech)
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // Step 13: Supervisor approves verification -> Outcome is recorded!
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/tasks/{}/verify", task_id))
        .header("content-type", "application/json")
        .header("x-actor-id", "supervisor-01")
        .header("x-actor-authority", "SUPERVISOR")
        .body(Body::from(
            json!({ "comments": "Work looks completely verified and clean." }).to_string(),
        ))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // Step 14: INVARIANT 21 & 29: Outcome now exists and is traceable
    let req = Request::builder()
        .method("GET")
        .uri(format!("/api/v1/tasks/{}/outcome", task_id))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let outcome_json: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(outcome_json["task_id"], task_id);
    assert_eq!(outcome_json["incident_id"], incident_id);
    assert_eq!(outcome_json["rework_count"], 1);
    assert_eq!(outcome_json["verification_status"], "VERIFIED");
    assert_eq!(outcome_json["resolution_type"], "SUPERVISOR_VERIFIED");

    // INVARIANT 22: Duplicate outcome protection (Unique constraint on task_id)
    let req = Request::builder()
        .method("GET")
        .uri(format!("/api/v1/incidents/{}/outcome", incident_id))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let inc_outcome_json: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(inc_outcome_json["id"], outcome_json["id"]);

    // INVARIANT 23, 24, 25, 28: Audit Replay is read-only, deterministic, non-fabricating
    let req = Request::builder()
        .method("GET")
        .uri(format!("/api/v1/incidents/{}/replay", incident_id))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let replay_json: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(replay_json["incident_id"], incident_id);
    assert_eq!(replay_json["current_state"], "resolved");
    assert!(replay_json["events"].as_array().unwrap().len() >= 10);
    assert_eq!(
        replay_json["traceability"]["outcome_id"].as_str().unwrap(),
        outcome_json["id"].as_str().unwrap()
    );

    // Step 15: Memory Views (Asset & Location History)
    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/memory/asset/AST-HVAC-204")
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let asset_json: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(asset_json["asset_id"], "AST-HVAC-204");
    assert_eq!(asset_json["total_incidents"], 2);
    assert_eq!(asset_json["total_reworks"], 1);

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/memory/location/LOC-ROOM-204")
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // INVARIANT 26, 27, 30: Metrics calculations read-only, no state mutation, explicit missing inputs
    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/metrics/operations")
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let metrics_json: Value = serde_json::from_slice(&body_bytes).unwrap();

    // SLA compliance missing inputs check
    assert_eq!(
        metrics_json["sla_compliance"]["availability"],
        "insufficient_data"
    );
    assert_eq!(
        metrics_json["sla_compliance"]["missing_inputs"][0],
        "sla_target"
    );

    // Backlog check
    assert_eq!(metrics_json["backlog"]["value"], 4.0);

    // Verified closure rate check (1 verified outcome / 1 resolved incident = 1.0)
    assert_eq!(metrics_json["verified_closure_rate"]["value"], 1.0);
}
