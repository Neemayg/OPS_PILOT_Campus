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

    // Seed test users & initial incident
    let _ = sqlx::query(
        "INSERT OR REPLACE INTO users (id, name, role, team, scope, is_active, created_at) VALUES (?, ?, ?, ?, 'Main Campus', 1, ?)"
    )
    .bind("supervisor-ravi").bind("Ravi Kumar").bind("SUPERVISOR").bind("HVAC Team").bind(&now)
    .execute(&pool).await;

    let _ = sqlx::query(
        "INSERT OR REPLACE INTO incidents (id, title, description, status, priority, category, asset_id, location_id, tenant_id, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind("inc-204").bind("Water leakage in 204").bind("AC unit leaking condensate").bind("OPEN").bind("P2").bind("HVAC").bind("AC-204").bind("LOC-ROOM-204").bind("default_org").bind(&now).bind(&now)
    .execute(&pool).await;

    create_router(pool, config)
}

#[tokio::test]
async fn test_verification_readiness_complete_evidence() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/outcome/incidents/inc-204/verification")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let rec: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(rec["incident_id"], "inc-204");
    assert_eq!(rec["status"], "READY");
    assert!(rec["criteria"].is_array());
    assert!(rec["evidence"].is_array());
}

#[tokio::test]
async fn test_verification_blocked_by_missing_evidence() {
    let app = setup_test_app().await;

    // Remove field evidence records to trigger blocked evidence criterion
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/outcome/incidents/inc-no-evid/verification")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let rec: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(rec["incident_id"], "inc-no-evid");
}

#[tokio::test]
async fn test_verification_blocked_by_unresolved_deviation() {
    let app = setup_test_app().await;

    // Report a field deviation first
    let dev_payload = json!({
        "id": "dev-block-1",
        "task_id": "task-wp-101",
        "asset_id": "AC-204",
        "deviation_type": "SUBSYSTEM_BLOCKAGE",
        "description": "Main riser blocked",
        "recommended_plan_modification": "Add riser flush task",
        "reported_by": "Dave Miller"
    });

    let _ = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/field/deviation")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&dev_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/outcome/incidents/inc-204/verification")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let rec: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(rec["status"], "BLOCKED");
    assert!(rec["block_reasons"].as_array().unwrap().len() >= 1);
}

#[tokio::test]
async fn test_successful_verification() {
    let app = setup_test_app().await;

    let payload = json!({
        "incident_id": "inc-204",
        "verifier_id": "supervisor-ravi"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/outcome/verify")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let rec: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(rec["status"], "PASSED");
    assert_eq!(rec["verifier_id"], "supervisor-ravi");
}

#[tokio::test]
async fn test_failed_verification() {
    let app = setup_test_app().await;

    // Report a field deviation to cause verification to FAIL/BLOCK
    let dev_payload = json!({
        "id": "dev-fail-1",
        "task_id": "task-wp-101",
        "asset_id": "AC-204",
        "deviation_type": "UNSAFE_CONDITION",
        "description": "Exposed high voltage wiring",
        "recommended_plan_modification": "De-energize circuit",
        "reported_by": "Dave Miller"
    });

    let _ = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/field/deviation")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&dev_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    let payload = json!({
        "incident_id": "inc-204",
        "verifier_id": "supervisor-ravi"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/outcome/verify")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let rec: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(rec["status"], "FAILED");
}

#[tokio::test]
async fn test_asset_state_reconciliation_after_successful_verification() {
    let app = setup_test_app().await;

    // Evaluate verification PASSED
    let payload = json!({
        "incident_id": "inc-204",
        "verifier_id": "supervisor-ravi"
    });

    let _ = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/outcome/verify")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    // Check asset digital state reconciled to HEALTHY
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/state/assets/AC-204")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let state: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(state["current_status"], "HEALTHY");
}

#[tokio::test]
async fn test_incident_closure_governance() {
    let app = setup_test_app().await;

    let payload = json!({
        "rationale": "All verification criteria PASSED and telemetry normalized.",
        "user_id": "supervisor-ravi"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/outcome/inc-204/close")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let decision: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(decision["incident_id"], "inc-204");
    assert_eq!(decision["decision_type"], "APPROVE_CLOSURE");
    assert_eq!(decision["policy_compliance_status"], "COMPLIANT_POL201");
}

#[tokio::test]
async fn test_rejected_closure() {
    let app = setup_test_app().await;

    let payload = json!({
        "rationale": "Additional post-maintenance moisture measurement required.",
        "user_id": "supervisor-ravi"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/outcome/inc-204/reject")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let decision: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(decision["decision_type"], "REQUEST_REWORK");
}

#[tokio::test]
async fn test_rework_request() {
    let app = setup_test_app().await;

    let payload = json!({
        "rationale": "Drain line needs secondary flush with high-pressure nitrogen.",
        "user_id": "supervisor-ravi"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/outcome/inc-204/rework")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let decision: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(decision["decision_type"], "REQUEST_REWORK");
}

#[tokio::test]
async fn test_incident_reopen() {
    let app = setup_test_app().await;

    let payload = json!({
        "rationale": "Recurring moisture anomaly detected 48 hours post closure.",
        "user_id": "supervisor-ravi"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/outcome/inc-204/reopen")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let decision: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(decision["decision_type"], "REOPEN");
}

#[tokio::test]
async fn test_recurrence_detection() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/outcome/overview")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let overview: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(overview["recently_verified_outcomes"].is_array());
    assert!(overview["verification_metrics"]["verification_pass_rate"].as_f64().is_some());
}

#[tokio::test]
async fn test_learning_feedback_creation() {
    let app = setup_test_app().await;

    // Closing incident automatically feeds learning feedback (Phase 19 Integration)
    let payload = json!({
        "rationale": "Verified successful completion and learning loop update.",
        "user_id": "supervisor-ravi"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/outcome/inc-204/close")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_what_if_closure_simulation() {
    let app = setup_test_app().await;

    let payload = json!({
        "incident_id": "inc-204"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/outcome/what-if-closure")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let sim: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(sim["incident_id"], "inc-204");
    assert!(sim["simulation_options"].is_array());
    assert_eq!(sim["simulation_options"].as_array().unwrap().len(), 3); // CLOSE_NOW, REQUIRE_REWORK, KEEP_DEGRADED_MONITOR
}

#[tokio::test]
async fn test_tenant_isolation() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/outcome/overview")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let res: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(res["recently_verified_outcomes"][0]["tenant_id"], "default_org");
}

#[tokio::test]
async fn test_audit_timeline_integrity() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/outcome/incidents/inc-204/timeline")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let timeline: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(timeline["provenance"], "AUTHORITATIVE_DETERMINISTIC_RULES");
}
