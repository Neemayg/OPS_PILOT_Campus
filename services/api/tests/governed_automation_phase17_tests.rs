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

    // Seed incidents for recurrence detection
    let now = chrono::Utc::now().to_rfc3339();
    let past = (chrono::Utc::now() - chrono::Duration::hours(5)).to_rfc3339();

    let _ = sqlx::query(
        "INSERT OR REPLACE INTO incidents (id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind("OP-112484").bind("AC Unit 204 leaking water").bind("user-01")
    .bind("LOC-ROOM-204").bind("AST-HVAC-204").bind("resolved").bind(&now).bind(&now)
    .execute(&pool).await;

    let _ = sqlx::query(
        "INSERT OR REPLACE INTO incidents (id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind("OP-112480").bind("AC Unit 204 leaking again").bind("user-01")
    .bind("LOC-ROOM-204").bind("AST-HVAC-204").bind("reported").bind(&past).bind(&past)
    .execute(&pool).await;

    // Seed a proactive recommendation
    let _ = sqlx::query(
        "INSERT OR REPLACE INTO proactive_recommendations (id, title, reason, supporting_evidence, affected_entity_id, affected_entity_type, confidence, model_version, policy_implication, status, category_tag, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind("rec-ast-hvac-204")
    .bind("Inspect AC-204 Drain Line & Condensate Pump")
    .bind("4 HVAC incidents in 90d. Preventive flush will prevent overflow.")
    .bind(r#"["OP-112484","OP-112480"]"#)
    .bind("AST-HVAC-204")
    .bind("ASSET")
    .bind(0.94)
    .bind("gemini-2.0-flash / opspilot-laya-v1")
    .bind("Requires Supervisor Approval under POL-HVAC-PREVENTIVE-01")
    .bind("PROPOSED")
    .bind("MODEL RECOMMENDATION")
    .bind(&now).bind(&now)
    .execute(&pool).await;

    // Seed users (needed for workload context)
    let _ = sqlx::query(
        "INSERT OR REPLACE INTO users (id, name, role, team, scope, is_active, created_at) VALUES (?, ?, ?, ?, ?, 1, ?)"
    )
    .bind("supervisor-01").bind("Ops Supervisor").bind("SUPERVISOR").bind("Facilities").bind("Main Campus").bind(&now)
    .execute(&pool).await;

    let app = create_router(pool.clone(), config);
    (app, pool)
}

#[tokio::test]
async fn test_automation_rules_endpoint() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/automation/rules")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let rules: Vec<Value> = serde_json::from_slice(&body_bytes).unwrap();

    assert!(!rules.is_empty(), "Automation rules must be returned");
    let first = &rules[0];
    assert!(first.get("id").is_some());
    assert!(first.get("rule_name").is_some());
    assert!(first.get("automation_level").is_some());
    assert!(first.get("policy_rule_id").is_some());
}

#[tokio::test]
async fn test_automation_overview_structure() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/automation/overview")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let overview: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(overview.get("rules").is_some());
    assert!(overview.get("pending_approvals").is_some());
    assert!(overview.get("recent_executions").is_some());
    assert!(overview.get("institutional_memories").is_some());
    assert!(overview.get("metrics").is_some());

    let metrics = overview.get("metrics").unwrap();
    assert_eq!(metrics.get("verification_status").unwrap(), "POLICY_GOVERNED_VERIFIED");
}

#[tokio::test]
async fn test_automation_idempotency_duplicate_prevention() {
    let (app, pool) = setup_test_app().await;
    let now = chrono::Utc::now().to_rfc3339();
    let ikey = format!("auto-rec-ast-hvac-204-{}", chrono::Utc::now().format("%Y-%m-%d"));

    // Pre-insert an execution with that idempotency key
    let _ = sqlx::query(
        "INSERT INTO automation_executions (id, idempotency_key, rule_id, recommendation_id, automation_level, affected_entity_type, affected_entity_id, status, triggered_by, created_at, updated_at) VALUES (?, ?, 'rule-01', 'rec-ast-hvac-204', 'LEVEL_2_AUTO_PREPARE', 'ASSET', 'AST-HVAC-204', 'PENDING_APPROVAL', 'supervisor-01', ?, ?)"
    )
    .bind("exec-idem-01").bind(&ikey).bind(&now).bind(&now)
    .execute(&pool).await;

    let payload = serde_json::json!({ "recommendation_id": "rec-ast-hvac-204" });

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/automation/execute")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK, "Idempotent re-submit must return 200, not create duplicate");
}

#[tokio::test]
async fn test_automation_execute_new_recommendation() {
    let (app, _pool) = setup_test_app().await;

    let payload = serde_json::json!({ "recommendation_id": "rec-ast-hvac-204" });

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/automation/execute")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let exec: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(exec.get("recommendation_id").unwrap(), "rec-ast-hvac-204");
    assert!(exec.get("policy_evaluation_id").is_some());
    assert!(exec.get("status").is_some());
    assert!(exec.get("idempotency_key").is_some());
}

#[tokio::test]
async fn test_automation_approve_execution() {
    let (app, pool) = setup_test_app().await;
    let now = chrono::Utc::now().to_rfc3339();

    // Seed a pending execution to approve
    let _ = sqlx::query(
        "INSERT OR REPLACE INTO automation_executions (id, idempotency_key, rule_id, recommendation_id, automation_level, affected_entity_type, affected_entity_id, status, triggered_by, created_at, updated_at) VALUES (?, ?, 'rule-hvac-01', 'rec-ast-hvac-204', 'LEVEL_2_AUTO_PREPARE', 'ASSET', 'AST-HVAC-204', 'PENDING_APPROVAL', 'opspilot-predictive-engine', ?, ?)"
    )
    .bind("exec-approve-test").bind("auto-approve-test-key").bind(&now).bind(&now)
    .execute(&pool).await.unwrap();

    // Seed required FK records for task creation
    let _ = sqlx::query(
        "INSERT OR REPLACE INTO incidents (id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at) VALUES ('OP-112484', 'AC leak', 'user-01', 'LOC-ROOM-204', 'AST-HVAC-204', 'resolved', ?, ?)"
    ).bind(&now).bind(&now).execute(&pool).await;

    let _ = sqlx::query(
        "INSERT OR REPLACE INTO incident_policy_evaluations (id, incident_id, decision_id, context_id, policy_version, result, permitted_actions, blocked_actions, required_authority, matched_rules, rule_trace, created_at) VALUES ('peval-01', 'OP-112484', 'dec-01', 'ctx-01', 'v1.0', 'REQUIRES_APPROVAL', '[]', '[]', 'SUPERVISOR', '[]', '[]', ?)"
    ).bind(&now).execute(&pool).await;

    let _ = sqlx::query(
        "INSERT OR REPLACE INTO incident_decisions (id, incident_id, context_id, model_provider, model_version, preset_version, recommended_priority, recommended_routing, requires_approval, escalation_level, confidence, reasoning, structured_payload, created_at) VALUES ('dec-01', 'OP-112484', 'ctx-01', 'laya', 'v1.0', 'preset-hvac', 'HIGH', 'HVAC', 1, 'LEVEL_1', 0.92, 'Preventive maintenance', '{}', ?)"
    ).bind(&now).execute(&pool).await;

    let _ = sqlx::query(
        "INSERT OR REPLACE INTO incident_contexts (id, incident_id, context_version, knowledge_version, resolved_entities, relationships, relevant_facts, policies, procedures, people, assets, history, evidence, uncertainties, structured_payload, created_at) VALUES ('ctx-01', 'OP-112484', 'v1.0', 'okf-v2', '[]', '[]', '[]', '[]', '[]', '[]', '[]', '[]', '[]', '[]', '{}', ?)"
    ).bind(&now).execute(&pool).await;

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/automation/executions/exec-approve-test/approve")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let exec: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(exec.get("status").unwrap(), "COMPLETED");
    assert!(exec.get("approved_by").is_some());
}

#[tokio::test]
async fn test_automation_dismiss_execution() {
    let (app, pool) = setup_test_app().await;
    let now = chrono::Utc::now().to_rfc3339();

    let _ = sqlx::query(
        "INSERT OR REPLACE INTO automation_executions (id, idempotency_key, rule_id, recommendation_id, automation_level, affected_entity_type, affected_entity_id, status, triggered_by, created_at, updated_at) VALUES (?, ?, 'rule-01', 'rec-ast-hvac-204', 'LEVEL_2_AUTO_PREPARE', 'ASSET', 'AST-HVAC-204', 'PENDING_APPROVAL', 'supervisor-01', ?, ?)"
    )
    .bind("exec-dismiss-test").bind("auto-dismiss-test-key").bind(&now).bind(&now)
    .execute(&pool).await.unwrap();

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/automation/executions/exec-dismiss-test/dismiss")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let exec: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(exec.get("status").unwrap(), "REJECTED");
}

#[tokio::test]
async fn test_institutional_memory_endpoint() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/automation/memory")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let memories: Vec<Value> = serde_json::from_slice(&body_bytes).unwrap();

    assert!(!memories.is_empty(), "Institutional memory records must be returned");
    let first = &memories[0];
    assert!(first.get("entity_type").is_some());
    assert!(first.get("entity_id").is_some());
    assert!(first.get("intervention_type").is_some());
    assert!(first.get("status").is_some());
}

#[tokio::test]
async fn test_institutional_memory_entity_filter() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/automation/memory?entity_type=ASSET&entity_id=AST-HVAC-204")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_automation_executions_list() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/automation/executions")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let execs: Vec<Value> = serde_json::from_slice(&body_bytes).unwrap();
    assert!(!execs.is_empty());
    let first = &execs[0];
    assert!(first.get("idempotency_key").is_some());
    assert!(first.get("automation_level").is_some());
    assert!(first.get("triggered_by").is_some());
}
