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
async fn test_preventive_planning_overview_endpoint() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/fleet-planning/overview")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let res: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(res["high_risk_assets_count"].as_i64().is_some());
    assert!(res["queued_preventive_items"].is_array());
    assert!(res["location_batches"].is_array());
    assert!(res["active_plans"].is_array());
    assert!(res["fleet_portfolio"]["total_assets"].as_i64().is_some());
}

#[tokio::test]
async fn test_get_fleet_portfolio_metrics() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/fleet-planning/portfolio")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let pf: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(pf["total_assets"].as_i64().unwrap() > 0);
    assert!(pf["risk_distribution_by_building"]["Block B"].is_object());
    assert!(pf["risk_distribution_by_subsystem"]["HVAC Condensate & Drainage"].is_object());
}

#[tokio::test]
async fn test_get_maintenance_priority_queue_evidence() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/fleet-planning/queue")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let queue: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(queue.is_array());
    let first = &queue[0];
    assert_eq!(first["asset_id"], "AC-204");
    assert!(first["priority_score"].as_f64().unwrap() > 80.0);
    assert!(first["contributing_evidence"].is_array());
}

#[tokio::test]
async fn test_get_location_batch_opportunities() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/fleet-planning/location-batches")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let batches: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(batches.is_array());
    let first = &batches[0];
    assert_eq!(first["location_id"], "LOC-BLOCK-B");
    assert!(first["hours_saved"].as_f64().unwrap() > 0.0);
}

#[tokio::test]
async fn test_propose_maintenance_plan_with_strategy() {
    let app = setup_test_app().await;

    let payload = json!({
        "strategy": "BATCH_BY_LOCATION"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/fleet-planning/plans/propose")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let plan: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(plan["strategy"], "BATCH_BY_LOCATION");
    assert_eq!(plan["approval_status"], "PROPOSED");
    assert!(plan["total_estimated_effort_hours"].as_f64().unwrap() > 0.0);
}

#[tokio::test]
async fn test_review_maintenance_plan_approval_triggers_orchestration() {
    let app = setup_test_app().await;

    let payload = json!({
        "plan_id": "plan-test-101",
        "decision": "APPROVE",
        "reviewer_id": "supervisor-ravi",
        "review_notes": "Approved for weekend execution window"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/fleet-planning/plans/review")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let plan: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(plan["id"], "plan-test-101");
    assert_eq!(plan["approval_status"], "APPROVED");
}

#[tokio::test]
async fn test_run_plan_what_if_simulation_strategy_comparison() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/fleet-planning/what-if")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let sim: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(sim["comparison_options"].is_array());
    assert_eq!(sim["comparison_options"].as_array().unwrap().len(), 3); // RISK_FIRST, BATCH_BY_LOCATION, MINIMUM_DISRUPTION
    assert_eq!(sim["recommended_strategy"], "BATCH_BY_LOCATION");
}
