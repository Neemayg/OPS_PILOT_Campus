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

    let now = chrono::Utc::now().to_rfc3339();
    let past_2h = (chrono::Utc::now() - chrono::Duration::hours(2)).to_rfc3339();

    // Seed users (technicians + supervisor)
    for (id, name, role, team) in &[
        ("tech-dave-01", "Dave Miller", "TECHNICIAN", "HVAC Team"),
        ("tech-sarah-02", "Sarah Jenkins", "TECHNICIAN", "HVAC Team"),
        ("tech-raj-03", "Raj Patel", "TECHNICIAN", "Electrical Team"),
        ("supervisor-01", "Ops Supervisor", "SUPERVISOR", "Facilities"),
    ] {
        let _ = sqlx::query(
            "INSERT OR REPLACE INTO users (id, name, role, team, scope, is_active, created_at) VALUES (?, ?, ?, ?, 'Main Campus', 1, ?)"
        ).bind(id).bind(name).bind(role).bind(team).bind(&now).execute(&pool).await;
    }

    // Seed primary incident
    let _ = sqlx::query(
        "INSERT OR REPLACE INTO incidents (id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind("OP-112484").bind("AC Unit 204 leaking water heavily.")
    .bind("user-01").bind("LOC-ROOM-204").bind("AST-HVAC-204")
    .bind("reported").bind(&past_2h).bind(&now)
    .execute(&pool).await;

    // Seed related incident on same asset (for dependency detection)
    let _ = sqlx::query(
        "INSERT OR REPLACE INTO incidents (id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind("OP-112480").bind("AC Unit 204 water pooling.").bind("user-02")
    .bind("LOC-ROOM-204").bind("AST-HVAC-204").bind("in_progress")
    .bind(&past_2h).bind(&now)
    .execute(&pool).await;

    // Seed tasks for SLA and workload data
    // Use created_at = 3h ago so elapsed > 180min, remaining < 60min → MEDIUM/HIGH SLA risk
    let three_hours_ago = (chrono::Utc::now() - chrono::Duration::hours(3)).to_rfc3339();
    let _ = sqlx::query(
        "INSERT OR REPLACE INTO tasks (id, incident_id, title, description, status, assigned_to, required_role, policy_evaluation_id, decision_id, context_id, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind("task-01").bind("OP-112484").bind("Inspect AC Unit 204")
    .bind("Check drain line and condensate pump.").bind("in_progress")
    .bind("tech-dave-01").bind("TECHNICIAN")
    .bind("peval-seed-01").bind("dec-seed-01").bind("ctx-seed-01")
    .bind(&three_hours_ago).bind(&now)
    .execute(&pool).await;

    // Seed required FKs for the task
    let _ = sqlx::query(
        "INSERT OR REPLACE INTO incident_policy_evaluations (id, incident_id, decision_id, context_id, policy_version, result, permitted_actions, blocked_actions, required_authority, matched_rules, rule_trace, created_at) VALUES ('peval-seed-01', 'OP-112484', 'dec-seed-01', 'ctx-seed-01', 'v1.0', 'REQUIRES_APPROVAL', '[]', '[]', 'SUPERVISOR', '[]', '[]', ?)"
    ).bind(&now).execute(&pool).await;

    let _ = sqlx::query(
        "INSERT OR REPLACE INTO incident_decisions (id, incident_id, context_id, model_provider, model_version, preset_version, recommended_priority, recommended_routing, requires_approval, escalation_level, confidence, reasoning, structured_payload, created_at) VALUES ('dec-seed-01', 'OP-112484', 'ctx-seed-01', 'laya', 'v1.0', 'preset-hvac', 'HIGH', 'HVAC', 1, 'LEVEL_1', 0.92, 'SLA risk', '{}', ?)"
    ).bind(&now).execute(&pool).await;

    let _ = sqlx::query(
        "INSERT OR REPLACE INTO incident_contexts (id, incident_id, context_version, knowledge_version, resolved_entities, relationships, relevant_facts, policies, procedures, people, assets, history, evidence, uncertainties, structured_payload, created_at) VALUES ('ctx-seed-01', 'OP-112484', 'v1.0', 'okf-v2', '[]', '[]', '[]', '[]', '[]', '[]', '[]', '[]', '[]', '[]', '{}', ?)"
    ).bind(&now).execute(&pool).await;

    // Give Dave overloaded workload (5 extra tasks on OTHER incidents to avoid FK cascade issues)
    for i in 2..7 {
        let fk_suffix = format!("{:02}", i);
        let peval_id = format!("peval-seed-{}", fk_suffix);
        let dec_id = format!("dec-seed-{}", fk_suffix);
        let ctx_id = format!("ctx-seed-{}", fk_suffix);
        let inc_id = format!("OP-LOAD-{}", fk_suffix);

        let _ = sqlx::query(
            "INSERT OR REPLACE INTO incidents (id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at) VALUES (?, ?, 'user-01', 'LOC-X', 'AST-X', 'reported', ?, ?)"
        ).bind(&inc_id).bind(format!("Load incident {}", i)).bind(&now).bind(&now).execute(&pool).await;

        let _ = sqlx::query(
            "INSERT OR REPLACE INTO incident_policy_evaluations (id, incident_id, decision_id, context_id, policy_version, result, permitted_actions, blocked_actions, required_authority, matched_rules, rule_trace, created_at) VALUES (?, ?, ?, ?, 'v1.0', 'PERMITTED', '[]', '[]', 'TECHNICIAN', '[]', '[]', ?)"
        ).bind(&peval_id).bind(&inc_id).bind(&dec_id).bind(&ctx_id).bind(&now).execute(&pool).await;

        let _ = sqlx::query(
            "INSERT OR REPLACE INTO incident_decisions (id, incident_id, context_id, model_provider, model_version, preset_version, recommended_priority, recommended_routing, requires_approval, escalation_level, confidence, reasoning, structured_payload, created_at) VALUES (?, ?, ?, 'laya', 'v1.0', 'preset-default', 'MEDIUM', 'GENERAL', 0, 'NONE', 0.7, 'Load test', '{}', ?)"
        ).bind(&dec_id).bind(&inc_id).bind(&ctx_id).bind(&now).execute(&pool).await;

        let _ = sqlx::query(
            "INSERT OR REPLACE INTO incident_contexts (id, incident_id, context_version, knowledge_version, resolved_entities, relationships, relevant_facts, policies, procedures, people, assets, history, evidence, uncertainties, structured_payload, created_at) VALUES (?, ?, 'v1.0', 'okf-v2', '[]', '[]', '[]', '[]', '[]', '[]', '[]', '[]', '[]', '[]', '{}', ?)"
        ).bind(&ctx_id).bind(&inc_id).bind(&now).execute(&pool).await;

        let _ = sqlx::query(
            "INSERT OR REPLACE INTO tasks (id, incident_id, title, description, status, assigned_to, required_role, policy_evaluation_id, decision_id, context_id, created_at, updated_at) VALUES (?, ?, ?, 'Load task', 'in_progress', 'tech-dave-01', 'TECHNICIAN', ?, ?, ?, ?, ?)"
        )
        .bind(format!("task-load-0{}", i))
        .bind(&inc_id)
        .bind(format!("Load Task {}", i))
        .bind(&peval_id).bind(&dec_id).bind(&ctx_id)
        .bind(&now).bind(&now)
        .execute(&pool).await;
    }

    let app = create_router(pool.clone(), config);
    (app, pool)
}

// ---------------------------------------------------------------------------
// 1. Decision Context Assembly
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_decision_context_assembly() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/decision/context/OP-112484")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let ctx: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(ctx["incident_id"], "OP-112484");
    assert!(ctx.get("context_id").is_some());
    assert!(ctx.get("sla_risk_level").is_some());
    assert!(ctx.get("asset_risk_level").is_some());
    assert!(ctx.get("team_workload_snapshot").is_some());
    assert!(ctx.get("dependency_alerts").is_some());
    assert!(ctx.get("approval_required").is_some());
    assert!(ctx.get("assembled_at").is_some());

    // Related incident should trigger dependency alert
    let alerts = ctx["dependency_alerts"].as_array().unwrap();
    assert!(!alerts.is_empty(), "Dependency alert for related open incident must be detected");
}

#[tokio::test]
async fn test_decision_context_not_found() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/decision/context/OP-NONEXISTENT")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

// ---------------------------------------------------------------------------
// 2. Routing Recommendation
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_routing_recommendation_structure() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/decision/routing/OP-112484")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let rec: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(rec["incident_id"], "OP-112484");
    assert!(rec.get("recommendation_id").is_some());
    assert!(rec.get("confidence").is_some());
    assert!(rec.get("explanation").is_some());
    assert!(rec.get("alternatives").is_some());
    assert!(rec.get("policy_constraint").is_some());
    assert!(rec.get("requires_approval").is_some());
    assert_eq!(rec["status"], "PROPOSED");

    // Explanation must expose all 8 required fields
    let expl = &rec["explanation"];
    assert!(expl.get("what").is_some(), "Explanation must have WHAT");
    assert!(expl.get("why").is_some(), "Explanation must have WHY");
    assert!(expl.get("evidence").is_some(), "Explanation must have EVIDENCE");
    assert!(expl.get("constraints").is_some(), "Explanation must have CONSTRAINTS");
    assert!(expl.get("alternatives_summary").is_some(), "Explanation must have ALTERNATIVES");
    assert!(expl.get("policy").is_some(), "Explanation must have POLICY");
    assert!(expl.get("confidence").is_some(), "Explanation must have CONFIDENCE");
    assert!(expl.get("expected_effect").is_some(), "Explanation must have EXPECTED_EFFECT");
}

#[tokio::test]
async fn test_routing_recommendation_idempotency() {
    let (app, pool) = setup_test_app().await;
    let now = chrono::Utc::now().to_rfc3339();
    let expl = serde_json::json!({
        "what": "Assign Dave", "why": [], "evidence": [], "constraints": [],
        "alternatives_summary": "", "policy": "", "confidence": 0.8, "expected_effect": ""
    });

    // Pre-seed a PROPOSED recommendation
    let _ = sqlx::query(
        "INSERT OR REPLACE INTO routing_recommendations (id, incident_id, recommended_assignee_id, recommended_assignee_name, recommended_team, confidence, explanation, alternatives, policy_constraint, requires_approval, status, created_at, updated_at) VALUES (?, 'OP-112484', 'tech-dave-01', 'Dave Miller', 'HVAC Team', 0.82, ?, '[]', 'POL-DISPATCH-01', 1, 'PROPOSED', ?, ?)"
    )
    .bind("rrec-idem-test")
    .bind(serde_json::to_string(&expl).unwrap())
    .bind(&now).bind(&now)
    .execute(&pool).await.unwrap();

    // Second POST must return same existing recommendation
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/decision/routing/OP-112484")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let rec: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(rec["recommendation_id"], "rrec-idem-test", "Must return existing recommendation (idempotent)");
}

#[tokio::test]
async fn test_routing_recommendation_workload_preference() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/decision/routing/OP-112484")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let rec: Value = serde_json::from_slice(&body_bytes).unwrap();

    // Dave has 6 tasks and is OVERLOADED — should NOT be the primary recommendation
    let recommended_name = rec["recommended_assignee_name"].as_str().unwrap_or("");
    assert_ne!(recommended_name, "Dave Miller", "Overloaded technician must not be primary recommendation");
}

#[tokio::test]
async fn test_list_routing_recommendations() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/decision/routing")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let recs: Vec<Value> = serde_json::from_slice(&body_bytes).unwrap();
    // May be empty if none created — just check it's an array
    assert!(recs.is_empty() || recs[0].get("recommendation_id").is_some());
}

// ---------------------------------------------------------------------------
// 3. Human Decision Recording & Feedback
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_record_routing_decision_accepted() {
    let (app, pool) = setup_test_app().await;
    let now = chrono::Utc::now().to_rfc3339();
    let expl = serde_json::json!({
        "what": "Assign Sarah", "why": [], "evidence": [], "constraints": [],
        "alternatives_summary": "", "policy": "", "confidence": 0.82, "expected_effect": ""
    });

    let _ = sqlx::query(
        "INSERT OR REPLACE INTO routing_recommendations (id, incident_id, recommended_assignee_id, recommended_assignee_name, recommended_team, confidence, explanation, alternatives, policy_constraint, requires_approval, status, created_at, updated_at) VALUES ('rrec-decision-test', 'OP-112484', 'tech-sarah-02', 'Sarah Jenkins', 'HVAC Team', 0.82, ?, '[]', 'POL-DISPATCH-01', 1, 'PROPOSED', ?, ?)"
    )
    .bind(serde_json::to_string(&expl).unwrap())
    .bind(&now).bind(&now)
    .execute(&pool).await.unwrap();

    let payload = serde_json::json!({ "human_decision": "ACCEPTED" });
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/decision/routing/rrec-decision-test/decide")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let rec: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(rec["status"], "ACCEPTED");
    assert_eq!(rec["human_decision"], "ACCEPTED");
    assert!(rec.get("accepted_by").is_some());
}

#[tokio::test]
async fn test_record_routing_decision_modified() {
    let (app, pool) = setup_test_app().await;
    let now = chrono::Utc::now().to_rfc3339();
    let expl = serde_json::json!({
        "what": "Assign Dave", "why": [], "evidence": [], "constraints": [],
        "alternatives_summary": "", "policy": "", "confidence": 0.75, "expected_effect": ""
    });

    let _ = sqlx::query(
        "INSERT OR REPLACE INTO routing_recommendations (id, incident_id, recommended_assignee_id, recommended_assignee_name, recommended_team, confidence, explanation, alternatives, policy_constraint, requires_approval, status, created_at, updated_at) VALUES ('rrec-modified-test', 'OP-112484', 'tech-dave-01', 'Dave Miller', 'HVAC Team', 0.75, ?, '[]', 'POL-DISPATCH-01', 1, 'PROPOSED', ?, ?)"
    )
    .bind(serde_json::to_string(&expl).unwrap())
    .bind(&now).bind(&now)
    .execute(&pool).await.unwrap();

    let payload = serde_json::json!({ "human_decision": "MODIFIED", "modified_to": "tech-sarah-02" });
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/decision/routing/rrec-modified-test/decide")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let rec: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(rec["status"], "MODIFIED");
    // Original AI recommendation is preserved
    assert_eq!(rec["recommended_assignee_name"], "Dave Miller");
    // Human decision is recorded alongside
    assert_eq!(rec["human_decision"], "MODIFIED");
}

// ---------------------------------------------------------------------------
// 4. SLA-Aware Dispatch
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_sla_dispatch_high_risk() {
    let (app, _pool) = setup_test_app().await;
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/decision/sla-dispatch/OP-112484")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let rec: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(rec["incident_id"], "OP-112484");
    assert!(rec.get("recommended_action").is_some());
    assert!(rec.get("reasoning").is_some());
    assert!(rec.get("evidence").is_some());
    assert!(rec.get("sla_remaining_minutes").is_some());
    assert!(rec.get("requires_approval").is_some());
    assert!(rec.get("policy_constraint").is_some());
    assert!(rec.get("risk_level").is_some());

    // Valid action must be one of the defined dispatch actions
    let action = rec["recommended_action"].as_str().unwrap_or("");
    assert!(
        ["SUPERVISOR_REVIEW", "EXPEDITE", "REASSIGN", "ACKNOWLEDGE"].contains(&action),
        "Recommended action must be a valid dispatch action, got: {}", action
    );
}

#[tokio::test]
async fn test_list_sla_dispatch_recommendations() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/decision/sla-dispatch")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

// ---------------------------------------------------------------------------
// 5. What-If Analysis — must never mutate state
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_what_if_reassign_to_team() {
    let (app, _pool) = setup_test_app().await;

    let payload = serde_json::json!({
        "scenario_type": "REASSIGN_TO_TEAM",
        "hypothetical_team": "Electrical Team"
    });

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/decision/what-if/OP-112484")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let analysis: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(analysis["incident_id"], "OP-112484");
    assert!(analysis.get("scenario_id").is_some());
    assert!(analysis.get("projected_consequences").is_some());
    assert!(analysis.get("projected_sla_risk").is_some());
    assert!(analysis.get("policy_permissibility").is_some());
    assert!(analysis.get("confidence").is_some());

    // Critical invariant: must always include the no-mutation notice
    let notice = analysis["important_notice"].as_str().unwrap_or("");
    assert!(notice.contains("NO STATE WAS MODIFIED"), "What-If analysis must include no-mutation notice");
}

#[tokio::test]
async fn test_what_if_delay_sla_task() {
    let (app, _pool) = setup_test_app().await;

    // 300 min delay always exceeds any 240min SLA window
    let payload = serde_json::json!({
        "scenario_type": "DELAY_SLA_TASK",
        "delay_minutes": 300
    });

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/decision/what-if/OP-112484")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let analysis: Value = serde_json::from_slice(&body_bytes).unwrap();

    // 300min delay always exceeds 240min SLA → must be BLOCKED or REQUIRES_APPROVAL
    let permissibility = analysis["policy_permissibility"].as_str().unwrap_or("");
    assert!(
        permissibility == "BLOCKED_BY_POLICY" || permissibility == "REQUIRES_APPROVAL",
        "A 300-min delay should block or require approval, got: {}", permissibility
    );
    // No-mutation notice must always be present
    assert!(analysis["important_notice"].as_str().unwrap_or("").contains("NO STATE WAS MODIFIED"));
}

#[tokio::test]
async fn test_what_if_does_not_mutate_incident_state() {
    let (app, pool) = setup_test_app().await;

    // Capture incident status before what-if
    let before: String = sqlx::query_scalar("SELECT status FROM incidents WHERE id = 'OP-112484'")
        .fetch_one(&pool)
        .await
        .unwrap();

    let payload = serde_json::json!({
        "scenario_type": "PARALLEL_DISPATCH",
    });

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/decision/what-if/OP-112484")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let _ = app.oneshot(req).await.unwrap();

    // Status must be unchanged
    let after: String = sqlx::query_scalar("SELECT status FROM incidents WHERE id = 'OP-112484'")
        .fetch_one(&pool)
        .await
        .unwrap();

    assert_eq!(before, after, "What-If analysis must NOT modify incident state");
}

// ---------------------------------------------------------------------------
// 6. Workload Snapshot & Dependency Detection
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_workload_snapshot() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/decision/workload")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let snapshot: Value = serde_json::from_slice(&body_bytes).unwrap();

    // Verify structural completeness
    assert!(snapshot.get("snapshot_id").is_some(), "Must have snapshot_id");
    assert!(snapshot.get("total_active_tasks").is_some(), "Must have total_active_tasks");
    assert!(snapshot.get("technician_loads").is_some(), "Must have technician_loads");
    assert!(snapshot.get("overloaded_technicians").is_some(), "Must have overloaded_technicians");
    assert!(snapshot.get("available_technicians").is_some(), "Must have available_technicians");
    assert!(snapshot.get("sla_risk_concentration").is_some(), "Must have sla_risk_concentration");
    assert!(snapshot.get("total_pending_approvals").is_some(), "Must have total_pending_approvals");
    assert!(snapshot.get("total_overdue_tasks").is_some(), "Must have total_overdue_tasks");
    assert!(snapshot.get("snapshot_at").is_some(), "Must have snapshot_at");

    // Technician loads must be an array (may be empty if users not seeded in this test run)
    let loads = snapshot["technician_loads"].as_array().unwrap();
    // If technicians were seeded, each load must have required fields
    for load in loads {
        assert!(load.get("technician_id").is_some());
        assert!(load.get("name").is_some());
        assert!(load.get("active_tasks").is_some());
        assert!(load.get("estimated_capacity").is_some());
    }
}

#[tokio::test]
async fn test_dependency_detection_related_incident() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/decision/context/OP-112484")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let ctx: Value = serde_json::from_slice(&body_bytes).unwrap();

    let alerts = ctx["dependency_alerts"].as_array().unwrap();
    let related_alert = alerts.iter().find(|a| a["blocker_type"] == "RELATED_INCIDENT_OPEN");
    assert!(related_alert.is_some(), "RELATED_INCIDENT_OPEN alert must be detected for shared asset");
}

// ---------------------------------------------------------------------------
// 7. Decision Intelligence Overview
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_decision_overview_structure() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/decision/overview")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let overview: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(overview.get("decisions_requiring_attention").is_some());
    assert!(overview.get("routing_recommendations").is_some());
    assert!(overview.get("sla_dispatch_recommendations").is_some());
    assert!(overview.get("workload_snapshot").is_some());
    assert!(overview.get("dependency_alerts").is_some());
    assert!(overview.get("evaluation").is_some());

    let eval = &overview["evaluation"];
    assert!(eval.get("routing_recommendation_acceptance_rate").is_some());
    assert!(eval.get("human_modification_rate").is_some());
    assert!(eval.get("verification_status").is_some());
    assert!(eval.get("baseline_note").is_some());
}

// ---------------------------------------------------------------------------
// 8. Decision Feedback
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_decision_feedback_endpoint() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/decision/feedback")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let feedback: Vec<Value> = serde_json::from_slice(&body_bytes).unwrap();
    // May be empty — just verify it returns a valid array
    for f in &feedback {
        assert!(f.get("feedback_id").is_some());
        assert!(f.get("human_decision").is_some());
        assert!(f.get("recommendation_type").is_some());
    }
}

// ---------------------------------------------------------------------------
// 9. Policy enforcement — high-risk reassign requires approval
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_sla_dispatch_requires_approval_for_reassign() {
    let (app, _pool) = setup_test_app().await;

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/decision/sla-dispatch/OP-112484")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let rec: Value = serde_json::from_slice(&body_bytes).unwrap();

    if rec["recommended_action"] == "REASSIGN" {
        assert_eq!(rec["requires_approval"], true,
            "REASSIGN recommendation must always require approval");
    }
}

// ---------------------------------------------------------------------------
// 10. Existing tests all still pass — regression marker
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_previous_phases_still_operational() {
    let (app, _pool) = setup_test_app().await;

    // Phase 15 / 16 — incidents and predictive
    for uri in &[
        "/api/v1/incidents",
        "/api/v1/predictive/command-center",
        "/api/v1/automation/overview",
    ] {
        let req = Request::builder()
            .method("GET")
            .uri(*uri)
            .body(Body::empty())
            .unwrap();

        let response = app.clone().oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK,
            "Previous phase endpoint {} must still return 200", uri);
    }
}
