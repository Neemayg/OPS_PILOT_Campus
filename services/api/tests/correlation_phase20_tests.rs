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

    // Seed test users & incidents
    let _ = sqlx::query(
        "INSERT OR REPLACE INTO users (id, name, role, team, scope, is_active, created_at) VALUES (?, ?, ?, ?, 'Main Campus', 1, ?)"
    )
    .bind("supervisor-ravi").bind("Ravi Kumar").bind("SUPERVISOR").bind("HVAC Team").bind(&now)
    .execute(&pool).await;

    create_router(pool, config)
}

#[tokio::test]
async fn test_correlation_overview_endpoint() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/correlation/overview")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let res: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(res["active_clusters"].is_array());
    assert!(res["recent_fused_incidents"].is_array());
    assert!(res["metrics"]["total_correlations_evaluated"].as_i64().is_some());
}

#[tokio::test]
async fn test_cross_channel_same_asset_correlation() {
    let app = setup_test_app().await;
    let now = chrono::Utc::now().to_rfc3339();

    let payload = json!({
        "primary_signal_id": "sig-wa-101",
        "secondary_signal_id": "sig-email-102",
        "primary_tenant_id": "default_org",
        "secondary_tenant_id": "default_org",
        "asset_a": "AST-HVAC-204",
        "asset_b": "AST-HVAC-204",
        "loc_a": "LOC-ROOM-204",
        "loc_b": "LOC-ROOM-204",
        "time_a_str": now,
        "time_b_str": now,
        "text_a": "WhatsApp: AC leaking water",
        "text_b": "Email: Water leak under AC-204"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/correlation/evaluate")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let res: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(res["correlation_state"], "CORRELATED");
    assert!(res["overall_confidence"].as_f64().unwrap() >= 0.85);
}

#[tokio::test]
async fn test_tenant_isolation_prevents_correlation() {
    let app = setup_test_app().await;
    let now = chrono::Utc::now().to_rfc3339();

    let payload = json!({
        "primary_signal_id": "sig-org1-101",
        "secondary_signal_id": "sig-org2-102",
        "primary_tenant_id": "org_alpha",
        "secondary_tenant_id": "org_beta",
        "asset_a": "AST-HVAC-204",
        "asset_b": "AST-HVAC-204",
        "loc_a": "LOC-ROOM-204",
        "loc_b": "LOC-ROOM-204",
        "time_a_str": now,
        "time_b_str": now,
        "text_a": "AC leaking",
        "text_b": "AC leaking"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/correlation/evaluate")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let res: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(res["correlation_state"], "UNRELATED");
    assert_eq!(res["overall_confidence"], 0.0);
}

#[tokio::test]
async fn test_unrelated_signal_separation() {
    let app = setup_test_app().await;
    let time_a = chrono::Utc::now().to_rfc3339();
    let time_b = (chrono::Utc::now() - chrono::Duration::hours(12)).to_rfc3339();

    let payload = json!({
        "primary_signal_id": "sig-101",
        "secondary_signal_id": "sig-999",
        "primary_tenant_id": "default_org",
        "secondary_tenant_id": "default_org",
        "asset_a": "AST-HVAC-204",
        "asset_b": "AST-LIGHT-901",
        "loc_a": "LOC-ROOM-204",
        "loc_b": "LOC-BUILDING-Z",
        "time_a_str": time_a,
        "time_b_str": time_b,
        "text_a": "AC leaking water",
        "text_b": "Flickering hallway light"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/correlation/evaluate")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let res: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(res["correlation_state"], "UNRELATED");
    assert!(res["overall_confidence"].as_f64().unwrap() < 0.55);
}

#[tokio::test]
async fn test_safe_incident_fusion_preserves_sources() {
    let app = setup_test_app().await;
    let now = chrono::Utc::now().to_rfc3339();

    let fuse_payload = json!({
        "primary_incident_id": "OP-112484",
        "tenant_id": "default_org",
        "sources": [
            {
                "signal_id": "sig-wa-101",
                "channel": "whatsapp",
                "sender": "+91 9876543210",
                "raw_content": "AC leaking water in 204",
                "normalized_summary": "AC water leak",
                "timestamp": now
            },
            {
                "signal_id": "sig-iot-102",
                "channel": "iot",
                "sender": "HUM-204",
                "raw_content": "Humidity spike +45%",
                "normalized_summary": "Humidity anomaly",
                "timestamp": now
            }
        ]
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/correlation/fuse")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&fuse_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let res: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(res["primary_incident_id"], "OP-112484");
    assert_eq!(res["signal_count"], 2);
    assert!(res["source_signals"].is_array());
    assert_eq!(res["source_signals"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn test_human_review_of_fusion_proposal() {
    let app = setup_test_app().await;

    // 1. Evaluate correlation to create record
    let eval_payload = json!({
        "primary_signal_id": "sig-amb-01",
        "secondary_signal_id": "sig-amb-02",
        "primary_tenant_id": "default_org",
        "secondary_tenant_id": "default_org",
        "asset_a": "AST-HVAC-204",
        "asset_b": "AST-HVAC-204",
        "loc_a": "LOC-ROOM-204",
        "loc_b": "LOC-ROOM-205",
        "time_a_str": chrono::Utc::now().to_rfc3339(),
        "time_b_str": chrono::Utc::now().to_rfc3339(),
        "text_a": "AC noise",
        "text_b": "Water leak nearby"
    });

    let eval_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/correlation/evaluate")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&eval_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    let body_bytes = axum::body::to_bytes(eval_res.into_body(), usize::MAX).await.unwrap();
    let corr: Value = serde_json::from_slice(&body_bytes).unwrap();
    let corr_id = corr["id"].as_str().unwrap();

    // 2. Submit human review APPROVE_MERGE
    let review_payload = json!({
        "correlation_id": corr_id,
        "human_decision": "APPROVE_MERGE",
        "reviewed_by": "supervisor-ravi",
        "notes": "Verified both relate to Block B HVAC line."
    });

    let review_res = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/correlation/review")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&review_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(review_res.status(), StatusCode::OK);
    let body_bytes2 = axum::body::to_bytes(review_res.into_body(), usize::MAX).await.unwrap();
    let reviewed: Value = serde_json::from_slice(&body_bytes2).unwrap();
    assert_eq!(reviewed["correlation_state"], "FUSED");
}

#[tokio::test]
async fn test_correlation_timeline_assembly() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/correlation/timeline/OP-112484")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let timeline: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(timeline.is_array());
    let steps = timeline.as_array().unwrap();
    assert!(steps.len() >= 5);
    assert_eq!(steps[0]["event_type"], "SIGNAL_RECEIVED");
}

#[tokio::test]
async fn test_what_if_correlation_simulation() {
    let app = setup_test_app().await;

    let payload = json!({
        "signal_ids": ["sig-wa-101", "sig-email-102", "sig-iot-103"]
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/correlation/what-if")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let result: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(result["duplicate_reduction_count"], 2);
    assert_eq!(result["policy_permissibility"], "PERMITTED");
}

#[tokio::test]
async fn test_root_cause_hypothesis_proposals() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/correlation/clusters/cluster-hvac-01/hypothesis")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let hypo: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(hypo["cluster_id"], "cluster-hvac-01");
    assert!(hypo["confidence_score"].as_f64().unwrap() >= 0.8);
    assert_eq!(hypo["requires_independent_verification"], true);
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
