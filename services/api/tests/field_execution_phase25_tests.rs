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

    // Seed test users
    let _ = sqlx::query(
        "INSERT OR REPLACE INTO users (id, name, role, team, scope, is_active, created_at) VALUES (?, ?, ?, ?, 'Main Campus', 1, ?)"
    )
    .bind("technician-dave").bind("Dave Miller").bind("TECHNICIAN").bind("HVAC Team").bind(&now)
    .execute(&pool).await;

    create_router(pool, config)
}

#[tokio::test]
async fn test_field_execution_overview_endpoint() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/field/overview")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let res: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(res["active_assigned_tasks_count"].as_i64().is_some());
    assert!(res["recent_evidence"].is_array());
    assert!(res["current_task_context"].is_object());
}

#[tokio::test]
async fn test_get_task_context_pack() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/field/context/task-wp-101")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let pack: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(pack["task_id"], "task-wp-101");
    assert_eq!(pack["asset_id"], "AC-204");
    assert!(pack["sop_steps"].is_array());
    assert!(pack["safety_requirements"].is_array());
    assert!(pack["policy_constraints"].is_array());
}

#[tokio::test]
async fn test_update_sop_step_status_progress() {
    let app = setup_test_app().await;

    let payload = json!({
        "task_id": "task-wp-101",
        "step_number": 2,
        "is_completed": true,
        "technician_id": "technician-dave"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/field/sop-step")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let step: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(step["step_number"].as_u64().unwrap(), 2);
    assert_eq!(step["is_completed"].as_bool().unwrap(), true);
}

#[tokio::test]
async fn test_submit_field_evidence_with_ai_interpretation_label() {
    let app = setup_test_app().await;

    let payload = json!({
        "id": "evid-test-99",
        "task_id": "task-wp-101",
        "asset_id": "AC-204",
        "evidence_type": "BEFORE_PHOTO",
        "content_or_path": "/uploads/test_before.jpg",
        "technician_notes": "Standing water in condensate tray",
        "captured_by": "Dave Miller",
        "timestamp": chrono::Utc::now().to_rfc3339()
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/field/evidence")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let evid: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(evid["id"], "evid-test-99");
    assert!(evid["integrity_hash"].as_str().unwrap().starts_with("sha256-"));
    assert!(evid["ai_interpretation"].as_str().unwrap().contains("AI-ASSISTED INTERPRETATION"));
}

#[tokio::test]
async fn test_query_field_copilot_multilingual_grounding() {
    let app = setup_test_app().await;

    let payload = json!({
        "task_id": "task-wp-101",
        "question": "Isme pehle drain line check karna hai?",
        "language": "HINGLISH"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/field/copilot")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let copilot: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(copilot["language"], "HINGLISH");
    assert!(copilot["answer"].as_str().unwrap().contains("SOP Step 1"));
    assert_eq!(copilot["grounded_sop_step"].as_u64().unwrap(), 1);
}

#[tokio::test]
async fn test_report_and_review_field_execution_deviation() {
    let app = setup_test_app().await;

    let report_payload = json!({
        "id": "dev-test-1",
        "task_id": "task-wp-101",
        "asset_id": "AC-204",
        "deviation_type": "SUBSYSTEM_BLOCKAGE",
        "description": "Shared riser drain line severely clogged",
        "recommended_plan_modification": "Add secondary flush task for main riser",
        "reported_by": "Dave Miller",
        "created_at": chrono::Utc::now().to_rfc3339()
    });

    let report_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/field/deviation")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&report_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(report_resp.status(), StatusCode::OK);

    let review_payload = json!({
        "deviation_id": "dev-test-1",
        "decision": "APPROVE",
        "supervisor_id": "supervisor-ravi",
        "review_notes": "Approved plan update for riser flush"
    });

    let review_resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/field/deviation/review")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&review_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(review_resp.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(review_resp.into_body(), usize::MAX).await.unwrap();
    let dev: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(dev["status"], "APPROVED_BY_SUPERVISOR");
}

#[tokio::test]
async fn test_check_verification_readiness() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/field/verification-readiness/task-wp-101")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let readiness: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(readiness["summary_status"].is_string());
    assert!(readiness["submitted_evidence_count"].as_i64().is_some());
}
