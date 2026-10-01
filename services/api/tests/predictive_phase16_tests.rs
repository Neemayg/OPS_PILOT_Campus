use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use opspilot_api::config::Config;
use opspilot_api::db::init_db;
use opspilot_api::http::create_router;
use serde_json::Value;
use std::sync::Arc;
use tower::ServiceExt;

async fn setup_test_app() -> (axum::Router, opspilot_api::db::DbPool) {
    let mut config = Config::from_env();
    config.auth_mode = "demo".to_string();
    let config = Arc::new(config);
    let pool = init_db("sqlite::memory:").await.unwrap();

    // Seed additional historical incidents to trigger recurrence & hotspot rules explicitly
    let now = chrono::Utc::now().to_rfc3339();
    let past = chrono::Utc::now() - chrono::Duration::hours(5);
    let past_str = past.to_rfc3339();

    let _ = sqlx::query(
        "INSERT OR REPLACE INTO incidents (id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind("OP-112480")
    .bind("AC Unit 204 leaking condensate water again")
    .bind("user-01")
    .bind("LOC-ROOM-204")
    .bind("AST-HVAC-204")
    .bind("reported")
    .bind(&past_str)
    .bind(&past_str)
    .execute(&pool)
    .await;

    let _ = sqlx::query(
        "INSERT OR REPLACE INTO incidents (id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind("OP-112475")
    .bind("AC Unit 204 drain line blocked in Block B")
    .bind("user-01")
    .bind("LOC-ROOM-204")
    .bind("AST-HVAC-204")
    .bind("reported")
    .bind(&now)
    .bind(&now)
    .execute(&pool)
    .await;

    let app = create_router(pool.clone(), config);
    (app, pool)
}

#[tokio::test]
async fn test_command_center_overview_endpoint() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/predictive/command-center")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let json_resp: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(json_resp.get("live_operations").is_some());
    assert!(json_resp.get("operational_risks").is_some());
    assert!(json_resp.get("proactive_intelligence").is_some());
    assert!(json_resp.get("evaluation_summary").is_some());

    let eval = json_resp.get("evaluation_summary").unwrap();
    assert_eq!(eval.get("verification_status").unwrap(), "OBSERVED_EVALUATED");
    assert!(eval.get("recurrence_detection_precision").unwrap().as_f64().unwrap() > 0.90);
}

#[tokio::test]
async fn test_recurrence_pattern_detection() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/predictive/recurrence")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let patterns: Vec<Value> = serde_json::from_slice(&body_bytes).unwrap();

    assert!(!patterns.is_empty(), "Recurrence patterns must be detected when multiple incidents exist for AST-HVAC-204");
    let first = &patterns[0];
    assert_eq!(first.get("category_tag").unwrap(), "DETERMINISTIC PATTERN");
    assert!(first.get("supporting_incidents").unwrap().is_array());
}

#[tokio::test]
async fn test_asset_risk_signals_and_explainability() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/predictive/asset-risk")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let signals: Vec<Value> = serde_json::from_slice(&body_bytes).unwrap();

    assert!(!signals.is_empty());
    let hvac_asset = signals.iter().find(|s| s.get("asset_id").unwrap() == "AST-HVAC-204").unwrap();
    assert!(hvac_asset.get("risk_level").unwrap() == "ELEVATED" || hvac_asset.get("risk_level").unwrap() == "CRITICAL");

    let reasons = hvac_asset.get("reasons").unwrap().as_array().unwrap();
    assert!(!reasons.is_empty(), "Risk signal must contain traceable explanation reasons");
}

#[tokio::test]
async fn test_operational_hotspots_clustering() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/predictive/hotspots")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let hotspots: Vec<Value> = serde_json::from_slice(&body_bytes).unwrap();

    assert!(!hotspots.is_empty(), "Operational hotspots must be detected for LOC-ROOM-204");
    let first = &hotspots[0];
    assert!(first.get("incident_count").unwrap().as_u64().unwrap() >= 2);
    assert_eq!(first.get("category_tag").unwrap(), "DETERMINISTIC PATTERN");
}

#[tokio::test]
async fn test_sla_risk_alerts() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/predictive/sla-risk")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let alerts: Vec<Value> = serde_json::from_slice(&body_bytes).unwrap();

    assert!(!alerts.is_empty(), "SLA risk alerts should be produced for open incidents");
    let first = &alerts[0];
    assert!(first.get("reasons").unwrap().as_array().unwrap().len() >= 1);
}

#[tokio::test]
async fn test_workload_context_aggregation() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/predictive/workload")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let workload: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(workload.get("technician_workloads").unwrap().is_array());
    assert!(workload.get("assigned_tasks_count").unwrap().as_u64().unwrap() >= 1);
}

#[tokio::test]
async fn test_proactive_recommendations_and_governance() {
    let (app, pool) = setup_test_app().await;

    // 1. Fetch recommendations
    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/predictive/recommendations")
        .body(Body::empty())
        .unwrap();

    let response = app.clone().oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let recs: Vec<Value> = serde_json::from_slice(&body_bytes).unwrap();
    assert!(!recs.is_empty());

    let rec_id = recs[0].get("recommendation_id").unwrap().as_str().unwrap();

    // Seed recommendation table with rec_id to test accept/dismiss endpoints
    let now = chrono::Utc::now().to_rfc3339();
    let _ = sqlx::query(
        "INSERT OR REPLACE INTO proactive_recommendations (id, title, reason, supporting_evidence, affected_entity_id, affected_entity_type, confidence, model_version, policy_implication, status, category_tag, created_at, updated_at) VALUES (?, 'Test Rec', 'Test Reason', '[]', 'AST-100', 'ASSET', 0.9, 'gemini', 'Policy', 'PROPOSED', 'MODEL RECOMMENDATION', ?, ?)",
    )
    .bind(rec_id)
    .bind(&now)
    .bind(&now)
    .execute(&pool)
    .await;

    // 2. Accept Recommendation
    let req_accept = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/predictive/recommendations/{}/accept", rec_id))
        .body(Body::empty())
        .unwrap();

    let res_accept = app.clone().oneshot(req_accept).await.unwrap();
    assert_eq!(res_accept.status(), StatusCode::OK);

    // 3. Dismiss Recommendation
    let req_dismiss = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/predictive/recommendations/{}/dismiss", rec_id))
        .body(Body::empty())
        .unwrap();

    let res_dismiss = app.oneshot(req_dismiss).await.unwrap();
    assert_eq!(res_dismiss.status(), StatusCode::OK);
}
