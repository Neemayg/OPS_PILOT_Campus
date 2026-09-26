use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use opspilot_api::config::Config;
use opspilot_api::db::init_db;
use opspilot_api::domain::policy::PolicyEvaluationInput;
use opspilot_api::http::create_router;
use opspilot_api::policy::evaluator::PolicyEvaluator;
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;

#[test]
fn test_invariant_1_2_3_evaluator_is_pure_no_side_effects() {
    let input = PolicyEvaluationInput {
        incident_id: "OP-9001".to_string(),
        decision_id: "dec-9001".to_string(),
        context_id: "ctx-9001".to_string(),
        actor_id: "usr-01".to_string(),
        actor_authority: "TECHNICIAN".to_string(),
        proposed_action: "CREATE_TASK".to_string(),
        recommended_priority: "NORMAL".to_string(),
        recommended_routing: "HVAC".to_string(),
        requires_approval: false,
        escalation_level: "NONE".to_string(),
        laya_confidence: 0.95,
        understanding_confidence: Some(0.92),
        is_safety_critical: false,
        is_tier3_action: false,
        has_unresolved_entities: false,
        policy_version: "POL-CAMPUSOPS-v1.0".to_string(),
    };

    let result = PolicyEvaluator::evaluate(&input);
    assert_eq!(result.result, "ALLOW");
    assert_eq!(input.incident_id, "OP-9001");
    assert_eq!(input.recommended_priority, "NORMAL");
}

#[test]
fn test_invariant_4_unknown_action_cannot_be_permitted() {
    let input = PolicyEvaluationInput {
        incident_id: "OP-9002".to_string(),
        decision_id: "dec-9002".to_string(),
        context_id: "ctx-9002".to_string(),
        actor_id: "usr-01".to_string(),
        actor_authority: "TECHNICIAN".to_string(),
        proposed_action: "INVALID_UNKNOWN_ACTION_99".to_string(),
        recommended_priority: "NORMAL".to_string(),
        recommended_routing: "HVAC".to_string(),
        requires_approval: false,
        escalation_level: "NONE".to_string(),
        laya_confidence: 0.95,
        understanding_confidence: Some(0.92),
        is_safety_critical: false,
        is_tier3_action: false,
        has_unresolved_entities: false,
        policy_version: "POL-CAMPUSOPS-v1.0".to_string(),
    };

    let result = PolicyEvaluator::evaluate(&input);
    assert_eq!(result.result, "CLARIFICATION_REQUIRED");
    assert!(!result
        .permitted_actions
        .contains(&"INVALID_UNKNOWN_ACTION_99".to_string()));
}

#[test]
fn test_invariant_6_missing_mandatory_context_cannot_produce_allow() {
    let input = PolicyEvaluationInput {
        incident_id: "OP-9003".to_string(),
        decision_id: "dec-9003".to_string(),
        context_id: "ctx-9003".to_string(),
        actor_id: "usr-01".to_string(),
        actor_authority: "SUPERVISOR".to_string(),
        proposed_action: "CREATE_TASK".to_string(),
        recommended_priority: "NORMAL".to_string(),
        recommended_routing: "HVAC".to_string(),
        requires_approval: false,
        escalation_level: "NONE".to_string(),
        laya_confidence: 0.95,
        understanding_confidence: Some(0.92),
        is_safety_critical: false,
        is_tier3_action: false,
        has_unresolved_entities: true,
        policy_version: "POL-CAMPUSOPS-v1.0".to_string(),
    };

    let result = PolicyEvaluator::evaluate(&input);
    assert_ne!(result.result, "ALLOW");
    assert_eq!(result.result, "CLARIFICATION_REQUIRED");
}

#[test]
fn test_invariant_7_tier3_action_cannot_become_autonomous() {
    let input = PolicyEvaluationInput {
        incident_id: "OP-9004".to_string(),
        decision_id: "dec-9004".to_string(),
        context_id: "ctx-9004".to_string(),
        actor_id: "usr-01".to_string(),
        actor_authority: "SUPERVISOR".to_string(),
        proposed_action: "CREATE_TASK".to_string(),
        recommended_priority: "CRITICAL".to_string(),
        recommended_routing: "Electrical".to_string(),
        requires_approval: true,
        escalation_level: "EMERGENCY".to_string(),
        laya_confidence: 0.99,
        understanding_confidence: Some(0.99),
        is_safety_critical: true,
        is_tier3_action: true,
        has_unresolved_entities: false,
        policy_version: "POL-CAMPUSOPS-v1.0".to_string(),
    };

    let result = PolicyEvaluator::evaluate(&input);
    assert_eq!(result.result, "ESCALATE");
    assert_eq!(result.required_authority, "FACILITIES_MANAGER");
}

#[test]
fn test_invariant_8_unauthorized_actor_cannot_gain_authority() {
    let input = PolicyEvaluationInput {
        incident_id: "OP-9005".to_string(),
        decision_id: "dec-9005".to_string(),
        context_id: "ctx-9005".to_string(),
        actor_id: "usr-student".to_string(),
        actor_authority: "STUDENT".to_string(),
        proposed_action: "CREATE_TASK".to_string(),
        recommended_priority: "HIGH".to_string(),
        recommended_routing: "HVAC".to_string(),
        requires_approval: true,
        escalation_level: "SUPERVISOR".to_string(),
        laya_confidence: 0.95,
        understanding_confidence: Some(0.90),
        is_safety_critical: false,
        is_tier3_action: false,
        has_unresolved_entities: false,
        policy_version: "POL-CAMPUSOPS-v1.0".to_string(),
    };

    let result = PolicyEvaluator::evaluate(&input);
    assert_eq!(result.result, "DENY");
    assert_eq!(result.required_authority, "SUPERVISOR");
}

#[test]
fn test_invariant_9_reproducibility() {
    let input = PolicyEvaluationInput {
        incident_id: "OP-9006".to_string(),
        decision_id: "dec-9006".to_string(),
        context_id: "ctx-9006".to_string(),
        actor_id: "usr-01".to_string(),
        actor_authority: "SUPERVISOR".to_string(),
        proposed_action: "CREATE_TASK".to_string(),
        recommended_priority: "HIGH".to_string(),
        recommended_routing: "HVAC".to_string(),
        requires_approval: true,
        escalation_level: "SUPERVISOR".to_string(),
        laya_confidence: 0.94,
        understanding_confidence: Some(0.90),
        is_safety_critical: false,
        is_tier3_action: false,
        has_unresolved_entities: false,
        policy_version: "POL-CAMPUSOPS-v1.0".to_string(),
    };

    let res1 = PolicyEvaluator::evaluate(&input);
    let res2 = PolicyEvaluator::evaluate(&input);

    assert_eq!(res1.result, res2.result);
    assert_eq!(res1.required_authority, res2.required_authority);
    assert_eq!(res1.matched_rules, res2.matched_rules);
}

// =====================================================================
// HARDENING GATE: INVARIANT 11 & ACTION-BY-ACTION REGRESSION SUITE
// =====================================================================

#[test]
fn test_invariant_11_no_unauthorized_actor_can_ever_receive_allow_for_any_action() {
    let actions = vec![
        "VIEW_INCIDENT",
        "REQUEST_CLARIFICATION",
        "CREATE_TASK",
        "ASSIGN_TASK",
        "NOTIFY_ASSIGNEE",
        "ESCALATE_INCIDENT",
        "CLOSE_INCIDENT",
    ];

    for action in actions {
        // Test with a completely unauthorized actor ("STUDENT" attempting privileged actions)
        if action == "CREATE_TASK"
            || action == "ASSIGN_TASK"
            || action == "NOTIFY_ASSIGNEE"
            || action == "ESCALATE_INCIDENT"
            || action == "CLOSE_INCIDENT"
        {
            let input = PolicyEvaluationInput {
                incident_id: "OP-INV11".to_string(),
                decision_id: "dec-INV11".to_string(),
                context_id: "ctx-INV11".to_string(),
                actor_id: "usr-unauthorized".to_string(),
                actor_authority: "STUDENT".to_string(),
                proposed_action: action.to_string(),
                recommended_priority: "NORMAL".to_string(),
                recommended_routing: "HVAC".to_string(),
                requires_approval: false,
                escalation_level: "NONE".to_string(),
                laya_confidence: 0.99, // Even with 99% AI confidence
                understanding_confidence: Some(0.99),
                is_safety_critical: false,
                is_tier3_action: false,
                has_unresolved_entities: false,
                policy_version: "POL-CAMPUSOPS-v1.0".to_string(),
            };

            let result = PolicyEvaluator::evaluate(&input);
            assert_ne!(
                result.result, "ALLOW",
                "SECURITY VIOLATION: Unauthorized actor received ALLOW for action {}",
                action
            );
            assert_eq!(result.result, "DENY");
        }
    }
}

#[test]
fn test_action_by_action_authorized_vs_unauthorized() {
    let cases = vec![
        ("CLOSE_INCIDENT", "STUDENT", false),
        ("CLOSE_INCIDENT", "SUPERVISOR", true),
        ("ESCALATE_INCIDENT", "STUDENT", false),
        ("ESCALATE_INCIDENT", "SUPERVISOR", true),
        ("ASSIGN_TASK", "STUDENT", false),
        ("ASSIGN_TASK", "TECHNICIAN", true),
        ("NOTIFY_ASSIGNEE", "STUDENT", false),
        ("NOTIFY_ASSIGNEE", "TECHNICIAN", true),
    ];

    for (action, authority, expect_allow_or_pass) in cases {
        let input = PolicyEvaluationInput {
            incident_id: "OP-ACT".to_string(),
            decision_id: "dec-ACT".to_string(),
            context_id: "ctx-ACT".to_string(),
            actor_id: "usr-test".to_string(),
            actor_authority: authority.to_string(),
            proposed_action: action.to_string(),
            recommended_priority: "NORMAL".to_string(),
            recommended_routing: "HVAC".to_string(),
            requires_approval: false,
            escalation_level: "NONE".to_string(),
            laya_confidence: 0.95,
            understanding_confidence: Some(0.95),
            is_safety_critical: false,
            is_tier3_action: false,
            has_unresolved_entities: false,
            policy_version: "POL-CAMPUSOPS-v1.0".to_string(),
        };

        let result = PolicyEvaluator::evaluate(&input);
        if !expect_allow_or_pass {
            assert_eq!(result.result, "DENY");
        } else {
            assert_ne!(result.result, "DENY");
        }
    }
}

#[test]
fn test_combination_high_priority_unauthorized_vs_authorized() {
    // High priority + Student -> DENY
    let input1 = PolicyEvaluationInput {
        incident_id: "OP-COMB1".to_string(),
        decision_id: "dec-COMB1".to_string(),
        context_id: "ctx-COMB1".to_string(),
        actor_id: "usr-student".to_string(),
        actor_authority: "STUDENT".to_string(),
        proposed_action: "CREATE_TASK".to_string(),
        recommended_priority: "HIGH".to_string(),
        recommended_routing: "HVAC".to_string(),
        requires_approval: true,
        escalation_level: "SUPERVISOR".to_string(),
        laya_confidence: 0.95,
        understanding_confidence: Some(0.95),
        is_safety_critical: false,
        is_tier3_action: false,
        has_unresolved_entities: false,
        policy_version: "POL-CAMPUSOPS-v1.0".to_string(),
    };
    let res1 = PolicyEvaluator::evaluate(&input1);
    assert_eq!(res1.result, "DENY");

    // High priority + Supervisor -> REQUIRES_APPROVAL
    let input2 = PolicyEvaluationInput {
        actor_authority: "SUPERVISOR".to_string(),
        ..input1
    };
    let res2 = PolicyEvaluator::evaluate(&input2);
    assert_eq!(res2.result, "REQUIRES_APPROVAL");
}

#[test]
fn test_precedence_regression_allow_condition_overridden_by_auth() {
    // Input satisfies all ALLOW conditions (valid routing, high confidence, low risk) EXCEPT actor authority
    let input = PolicyEvaluationInput {
        incident_id: "OP-REG".to_string(),
        decision_id: "dec-REG".to_string(),
        context_id: "ctx-REG".to_string(),
        actor_id: "usr-student".to_string(),
        actor_authority: "STUDENT".to_string(),
        proposed_action: "ASSIGN_TASK".to_string(), // Requires Technician
        recommended_priority: "NORMAL".to_string(),
        recommended_routing: "HVAC".to_string(),
        requires_approval: false,
        escalation_level: "NONE".to_string(),
        laya_confidence: 0.99,
        understanding_confidence: Some(0.99),
        is_safety_critical: false,
        is_tier3_action: false,
        has_unresolved_entities: false,
        policy_version: "POL-CAMPUSOPS-v1.0".to_string(),
    };

    let result = PolicyEvaluator::evaluate(&input);
    assert_ne!(result.result, "ALLOW");
    assert_eq!(result.result, "DENY");
    assert_eq!(result.matched_rules[0], "POL-CAMPUSOPS-AUTH-001");
}

#[tokio::test]
async fn test_slice_e_http_endpoints_and_prerequisites() {
    let config = Arc::new(Config::from_env());
    let db_url = format!("sqlite::memory:");
    let pool = init_db(&db_url).await.unwrap();

    // 1. Create Incident
    let app = create_router(pool.clone(), config.clone());
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/incidents")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"raw_signal": "Sparks and smoke coming from electrical DB box in Block B"})
                .to_string(),
        ))
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let inc: Value = serde_json::from_slice(&bytes).unwrap();
    let inc_id = inc["id"].as_str().unwrap();

    // 2. Missing Prerequisite Check: Policy evaluation without Gemini/Context/Decision fails 422
    let app = create_router(pool.clone(), config.clone());
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/incidents/{}/policy-evaluation", inc_id))
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // 3. Populate Prerequisites: Gemini -> Context -> Decision
    let app = create_router(pool.clone(), config.clone());
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/incidents/{}/understand", inc_id))
        .body(Body::empty())
        .unwrap();
    let _ = app.oneshot(req).await.unwrap();

    let app = create_router(pool.clone(), config.clone());
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/incidents/{}/context", inc_id))
        .body(Body::empty())
        .unwrap();
    let _ = app.oneshot(req).await.unwrap();

    let app = create_router(pool.clone(), config.clone());
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/incidents/{}/decision", inc_id))
        .body(Body::empty())
        .unwrap();
    let _ = app.oneshot(req).await.unwrap();

    // 4. Policy Evaluation Success
    let app = create_router(pool.clone(), config.clone());
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/incidents/{}/policy-evaluation", inc_id))
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let pol_res: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(pol_res["incident_id"], inc_id);
    assert_eq!(pol_res["policy_version"], "POL-CAMPUSOPS-v1.0");

    // 5. Retrieve Policy Evaluation
    let app = create_router(pool.clone(), config.clone());
    let req = Request::builder()
        .uri(format!("/api/v1/incidents/{}/policy-evaluation", inc_id))
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // 6. Invariant Check: Incident status remains 'reported'
    let app = create_router(pool.clone(), config.clone());
    let req = Request::builder()
        .uri(format!("/api/v1/incidents/{}", inc_id))
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let final_inc: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(final_inc["status"], "reported");
}
