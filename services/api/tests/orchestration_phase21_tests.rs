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
    .bind("supervisor-ravi").bind("Ravi Kumar").bind("SUPERVISOR").bind("HVAC Team").bind(&now)
    .execute(&pool).await;

    create_router(pool, config)
}

#[tokio::test]
async fn test_orchestration_overview_endpoint() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/orchestration/overview")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let res: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(res["active_work_packages"].is_array());
    assert!(res["pending_plan_approvals"].is_array());
    assert!(res["total_active_tasks"].as_i64().is_some());
}

#[tokio::test]
async fn test_propose_multi_team_resolution_plan() {
    let app = setup_test_app().await;

    let payload = json!({
        "incident_id": "OP-112484",
        "cluster_id": "cluster-hvac-01",
        "strategy": "PREVENTIVE_RESOLUTION",
        "tenant_id": "default_org"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/orchestration/plans/propose")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let plan: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(plan["incident_id"], "OP-112484");
    assert_eq!(plan["strategy"], "PREVENTIVE_RESOLUTION");
    assert!(plan["proposed_tasks"].is_array());
    let tasks = plan["proposed_tasks"].as_array().unwrap();
    assert_eq!(tasks.len(), 4);
    assert_eq!(tasks[0]["is_blocked"], false);
    assert_eq!(tasks[1]["is_blocked"], true); // Dependent task blocked
    assert!(plan["required_teams"].as_array().unwrap().len() >= 3);
}

#[tokio::test]
async fn test_supervisor_review_and_approve_plan() {
    let app = setup_test_app().await;

    // 1. Propose plan
    let propose_payload = json!({
        "incident_id": "OP-112484",
        "strategy": "FASTEST_SAFE_RESOLUTION"
    });

    let prop_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/orchestration/plans/propose")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&propose_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    let body_bytes = axum::body::to_bytes(prop_res.into_body(), usize::MAX).await.unwrap();
    let plan: Value = serde_json::from_slice(&body_bytes).unwrap();
    let plan_id = plan["id"].as_str().unwrap();

    // 2. Review APPROVE_PLAN
    let review_payload = json!({
        "plan_id": plan_id,
        "action": "APPROVE_PLAN",
        "reviewed_by": "supervisor-ravi",
        "notes": "Approved multi-team resolution plan."
    });

    let review_res = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/orchestration/plans/review")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&review_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(review_res.status(), StatusCode::OK);
    let body_bytes2 = axum::body::to_bytes(review_res.into_body(), usize::MAX).await.unwrap();
    let approved: Value = serde_json::from_slice(&body_bytes2).unwrap();
    assert_eq!(approved["status"], "APPROVED");
}

#[tokio::test]
async fn test_execute_plan_creates_work_package_and_tasks() {
    let app = setup_test_app().await;

    // Propose & Approve Plan
    let propose_payload = json!({ "incident_id": "OP-112484" });
    let prop_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/orchestration/plans/propose")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&propose_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    let body_bytes = axum::body::to_bytes(prop_res.into_body(), usize::MAX).await.unwrap();
    let plan: Value = serde_json::from_slice(&body_bytes).unwrap();
    let plan_id = plan["id"].as_str().unwrap();

    let review_payload = json!({
        "plan_id": plan_id,
        "action": "APPROVE_PLAN",
        "reviewed_by": "supervisor-ravi"
    });
    let _ = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/orchestration/plans/review")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&review_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    // Execute Plan
    let exec_res = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/orchestration/plans/{}/execute", plan_id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(exec_res.status(), StatusCode::OK);
    let body_bytes2 = axum::body::to_bytes(exec_res.into_body(), usize::MAX).await.unwrap();
    let wp: Value = serde_json::from_slice(&body_bytes2).unwrap();

    assert_eq!(wp["status"], "IN_PROGRESS");
    assert_eq!(wp["total_tasks"], 4);
    assert_eq!(wp["blocked_tasks"], 3);
}

#[tokio::test]
async fn test_what_if_resolution_plan_comparison() {
    let app = setup_test_app().await;

    let payload = json!({
        "incident_id": "OP-112484"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/orchestration/what-if-plan")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let res: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(res["incident_id"], "OP-112484");
    assert!(res["options"].is_array());
    let options = res["options"].as_array().unwrap();
    assert_eq!(options.len(), 3); // Plan A, B, C
    assert_eq!(res["recommended_plan_index"], 1); // Plan B
}

#[tokio::test]
async fn test_previous_phases_still_operational() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}
