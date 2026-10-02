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
async fn test_predictive_overview_endpoint() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/predictive-maintenance/overview")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let res: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(res["at_risk_assets_count"].as_i64().is_some());
    assert!(res["active_failure_risk_signals"].is_array());
    assert!(res["pending_recommendations"].is_array());
    assert!(res["worsening_trends_summary"].is_array());
    assert!(res["confidence_distribution"]["HIGH_CONFIDENCE"].as_i64().is_some());
}

#[tokio::test]
async fn test_asset_health_insufficient_data_handling() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/predictive-maintenance/health/AC-UNKNOWN-999")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let health: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(health["asset_id"], "AC-UNKNOWN-999");
    assert_eq!(health["confidence_level"], "INSUFFICIENT_DATA");
}

#[tokio::test]
async fn test_telemetry_trend_analysis_filters_bad_data() {
    let app = setup_test_app().await;

    // Ingest 1 normal telemetry observation
    let payload_normal = json!({
        "sensor_id": "HUM-204",
        "asset_id": "AC-204",
        "location_id": "LOC-ROOM-204",
        "metric_name": "humidity",
        "value": 45.0,
        "unit": "%",
        "is_simulated": true,
        "tenant_id": "default_org"
    });

    let _ = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/state/telemetry")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload_normal).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    // Ingest 1 bad observation (missing heartbeat)
    let payload_bad = json!({
        "sensor_id": "HUM-204",
        "asset_id": "AC-204",
        "location_id": "LOC-ROOM-204",
        "metric_name": "heartbeat",
        "value": 0.0,
        "unit": "status",
        "is_simulated": true,
        "tenant_id": "default_org"
    });

    let _ = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/state/telemetry")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload_bad).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/predictive-maintenance/trend/AC-204/humidity")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let trend: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(trend["metric_name"], "humidity");
    assert!(trend["sample_count"].as_i64().unwrap() >= 1);
}

#[tokio::test]
async fn test_evaluate_failure_risk_signal() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/predictive-maintenance/risk-signal/AC-204")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let signal: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(signal["asset_id"], "AC-204");
    assert!(signal["risk_state"].is_string());
    assert!(signal["failure_horizon"].is_string());
    assert!(signal["evidence"].is_array());
}

#[tokio::test]
async fn test_generate_governed_recommendation() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/predictive-maintenance/recommendation/AC-204")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let rec: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(rec["asset_id"], "AC-204");
    assert_eq!(rec["status"], "PROPOSED");
    assert!(rec["proposed_action"].is_string());
    assert!(rec["policy_permissibility"].is_string());
}

#[tokio::test]
async fn test_maintenance_history_operations() {
    let app = setup_test_app().await;

    let new_entry = json!({
        "id": "maint-hist-test-1",
        "asset_id": "AC-204",
        "maintenance_type": "PREVENTIVE",
        "description": "Flushed drain line and replaced inline filter",
        "performed_by": "Dave Miller",
        "verification_outcome": "VERIFIED_SUCCESSFUL",
        "completion_timestamp": chrono::Utc::now().to_rfc3339()
    });

    let record_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/predictive-maintenance/history")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&new_entry).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(record_resp.status(), StatusCode::OK);

    let get_resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/predictive-maintenance/history/AC-204")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(get_resp.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(get_resp.into_body(), usize::MAX).await.unwrap();
    let history: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(history.is_array());
    assert!(history.as_array().unwrap().len() >= 1);
}

#[tokio::test]
async fn test_what_if_maintenance_simulation() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/predictive-maintenance/what-if/AC-204")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let sim: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(sim["asset_id"], "AC-204");
    assert!(sim["options"].is_array());
    assert_eq!(sim["options"].as_array().unwrap().len(), 3); // DO_NOTHING, INSPECT, PREVENTIVE_ACTION
}
