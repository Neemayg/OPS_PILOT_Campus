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
async fn test_state_overview_endpoint() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/state/overview")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let res: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(res["total_monitored_assets"].as_i64().is_some());
    assert!(res["active_anomalies"].is_array());
    assert!(res["recent_observations"].is_array());
    assert!(res["sensor_health_summary"]["healthy_sensors"].as_i64().is_some());
}

#[tokio::test]
async fn test_telemetry_ingestion_normal_observation() {
    let app = setup_test_app().await;

    let payload = json!({
        "sensor_id": "HUM-204",
        "asset_id": "AST-HVAC-204",
        "location_id": "LOC-ROOM-204",
        "metric_name": "humidity",
        "value": 45.0, // Normal range 30-65%
        "unit": "%",
        "is_simulated": true,
        "tenant_id": "default_org"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/state/telemetry")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let obs: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(obs["sensor_health"], "NORMAL");
    assert_eq!(obs["interpretation"], "NORMAL_OBSERVATION");
}

#[tokio::test]
async fn test_telemetry_anomaly_and_degraded_state_trigger() {
    let app = setup_test_app().await;

    let payload = json!({
        "sensor_id": "HUM-204",
        "asset_id": "AST-HVAC-204",
        "location_id": "LOC-ROOM-204",
        "metric_name": "humidity",
        "value": 88.0, // Exceeds baseline max 65%
        "unit": "%",
        "is_simulated": true,
        "tenant_id": "default_org"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/state/telemetry")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let obs: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(obs["interpretation"], "ANOMALY");
}

#[tokio::test]
async fn test_sensor_failure_missing_heartbeat() {
    let app = setup_test_app().await;

    let payload = json!({
        "sensor_id": "HUM-FAIL-909",
        "asset_id": "AST-HVAC-909",
        "location_id": "LOC-ROOM-909",
        "metric_name": "heartbeat",
        "value": 0.0, // Missing heartbeat
        "unit": "status",
        "is_simulated": true,
        "tenant_id": "default_org"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/state/telemetry")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let obs: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(obs["sensor_health"], "MISSING_HEARTBEAT");
    assert_eq!(obs["interpretation"], "ANOMALY");
}

#[tokio::test]
async fn test_asset_digital_state_360_retrieval() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/state/assets/AST-HVAC-204")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let state: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(state["asset_id"], "AST-HVAC-204");
    assert!(state["live_environmental"]["humidity_pct"].as_f64().is_some());
    assert!(state["recent_telemetry"].is_array());
    assert!(state["active_anomalies"].is_array());
}

#[tokio::test]
async fn test_what_if_state_simulation() {
    let app = setup_test_app().await;

    let payload = json!({
        "asset_id": "AST-HVAC-204",
        "anomaly_duration_hours": 3
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/state/what-if-simulation")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let sim: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(sim["projected_status"], "UNAVAILABLE");
    assert_eq!(sim["projected_sla_risk"], "BREACH_IMMINENT");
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
