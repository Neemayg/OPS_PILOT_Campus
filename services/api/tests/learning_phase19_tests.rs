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

    // Seed test user
    let _ = sqlx::query(
        "INSERT OR REPLACE INTO users (id, name, role, team, scope, is_active, created_at) VALUES (?, ?, ?, ?, 'Main Campus', 1, ?)"
    )
    .bind("supervisor-ravi").bind("Ravi Kumar").bind("SUPERVISOR").bind("HVAC Team").bind(&now)
    .execute(&pool).await;

    create_router(pool, config)
}

#[tokio::test]
async fn test_learning_overview_endpoint() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/learning/overview")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let res: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(res["overall_acceptance_rate"].as_f64().is_some());
    assert!(res["quality_metrics"].is_array());
    assert!(res["active_signals"].is_array());
    assert!(res["pending_proposals"].is_array());
}

#[tokio::test]
async fn test_submit_feedback_and_quality_update() {
    let app = setup_test_app().await;

    let payload = json!({
        "incident_id": "inc-test-101",
        "recommendation_type": "assignment_recommendation",
        "ai_recommendation": "Assign to Dave Miller",
        "human_decision": "MODIFIED",
        "human_modified_choice": "HVAC Team Queue",
        "reason_code": "wrong_team",
        "reason_notes": "Dave Miller is on scheduled Leave",
        "recorded_by": "supervisor-ravi"
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/learning/feedback")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let res: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(res["incident_id"], "inc-test-101");
    assert_eq!(res["human_decision"], "MODIFIED");
    assert_eq!(res["reason_code"], "wrong_team");
}

#[tokio::test]
async fn test_decision_journey_timeline() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/learning/journey/inc-test-101")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let res: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(res["incident_id"], "inc-test-101");
    assert!(res["timeline"].is_array());
    let timeline = res["timeline"].as_array().unwrap();
    assert_eq!(timeline.len(), 6);
    assert_eq!(timeline[0]["step_name"], "RECOMMENDED");
    assert_eq!(timeline[5]["step_name"], "VERIFIED_OUTCOME");
}

#[tokio::test]
async fn test_create_and_review_improvement_proposal() {
    let app = setup_test_app().await;

    // 1. Create Proposal
    let create_payload = json!({
        "title": "Update Building B Filter Routine",
        "description": "Frequent manual corrections on Building B air filter replacements",
        "evidence": "8 manual reassignments in last 30 days",
        "affected_workflow": "entity_resolution",
        "recommended_improvement": "Add 'Annex West Filter' alias",
        "expected_effect": "Improve accuracy to 98%",
        "risk_score": 0.02
    });

    let create_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/learning/proposals")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&create_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(create_res.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(create_res.into_body(), usize::MAX).await.unwrap();
    let proposal: Value = serde_json::from_slice(&body_bytes).unwrap();
    let prop_id = proposal["id"].as_str().unwrap();
    assert_eq!(proposal["status"], "PENDING");

    // 2. Review Proposal (ACCEPT -> Creates Versioned Config)
    let review_payload = json!({
        "action": "ACCEPT",
        "reviewed_by": "admin-neemay",
        "notes": "Approved for production rollout"
    });

    let review_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/learning/proposals/{}/review", prop_id))
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&review_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(review_res.status(), StatusCode::OK);
    let body_bytes2 = axum::body::to_bytes(review_res.into_body(), usize::MAX).await.unwrap();
    let reviewed_prop: Value = serde_json::from_slice(&body_bytes2).unwrap();
    assert_eq!(reviewed_prop["status"], "ACCEPTED");
    assert_eq!(reviewed_prop["reviewed_by"], "admin-neemay");

    // 3. Verify Versioned Configuration Was Created
    let config_res = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/learning/configurations")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(config_res.status(), StatusCode::OK);
    let body_bytes3 = axum::body::to_bytes(config_res.into_body(), usize::MAX).await.unwrap();
    let configs: Value = serde_json::from_slice(&body_bytes3).unwrap();
    assert!(configs.as_array().unwrap().len() >= 1);
}

#[tokio::test]
async fn test_configuration_rollback() {
    let app = setup_test_app().await;

    // Fetch initial config
    let list_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/learning/configurations")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    let body_bytes = axum::body::to_bytes(list_res.into_body(), usize::MAX).await.unwrap();
    let configs: Value = serde_json::from_slice(&body_bytes).unwrap();
    let cfg_id = configs[0]["id"].as_str().unwrap();

    // Rollback
    let rollback_res = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/learning/configurations/{}/rollback", cfg_id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(rollback_res.status(), StatusCode::OK);
    let body_bytes2 = axum::body::to_bytes(rollback_res.into_body(), usize::MAX).await.unwrap();
    let rolled: Value = serde_json::from_slice(&body_bytes2).unwrap();
    assert_eq!(rolled["status"], "ROLLED_BACK");
}

#[tokio::test]
async fn test_model_eval_suite_run() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/learning/model-eval/run")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let eval: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(eval["model_provider"], "Gemini");
    assert_eq!(eval["total_cases"], 50);
    assert_eq!(eval["regression_detected"], false);
}

#[tokio::test]
async fn test_decision_experiments_ab_test() {
    let app = setup_test_app().await;

    let payload = json!({
        "experiment_name": "SLA Alert Threshold Comparison",
        "strategy_a": "Dynamic 60m SLA Buffer",
        "strategy_b": "Static 90m SLA Buffer",
        "traffic_split": 0.5
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/learning/experiments")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let exp: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(exp["experiment_name"], "SLA Alert Threshold Comparison");
    assert_eq!(exp["status"], "ACTIVE");
}

#[tokio::test]
async fn test_offline_feedback_synchronization() {
    let app = setup_test_app().await;

    let sync_payload = json!({
        "device_id": "field-tablet-ravi-09",
        "items": [
            {
                "incident_id": "inc-offline-201",
                "recommendation_type": "entity_resolution",
                "ai_recommendation": "Resolved to BLD-A",
                "human_decision": "ACCEPTED",
                "recorded_by": "tech-ravi"
            },
            {
                "incident_id": "inc-offline-202",
                "recommendation_type": "routing",
                "ai_recommendation": "Assign to Facilities Queue",
                "human_decision": "MODIFIED",
                "human_modified_choice": "HVAC Queue",
                "reason_code": "wrong_team",
                "recorded_by": "tech-ravi"
            }
        ]
    });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/learning/offline-sync")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&sync_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let res: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(res["status"], "SYNCED");
    assert_eq!(res["synced_count"], 2);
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
