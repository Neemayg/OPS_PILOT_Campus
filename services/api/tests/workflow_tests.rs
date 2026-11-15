use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use opspilot_api::config::Config;
use opspilot_api::db::{init_db, DbPool};
use opspilot_api::http::create_router;
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;

async fn setup_test_db() -> (DbPool, Arc<Config>) {
    let config = Arc::new(Config::from_env());
    let db_url = "sqlite::memory:".to_string();
    let pool = init_db(&db_url).await.unwrap();
    (pool, config)
}

async fn send_req(
    pool: &DbPool,
    config: &Arc<Config>,
    method: &str,
    uri: &str,
    body: Option<Value>,
    actor_id: Option<&str>,
    actor_authority: Option<&str>,
) -> (StatusCode, Value) {
    let app = create_router(pool.clone(), config.clone());
    let mut builder = Request::builder().method(method).uri(uri);

    if body.is_some() {
        builder = builder.header("content-type", "application/json");
    }
    if let Some(id) = actor_id {
        builder = builder.header("x-actor-id", id);
    }
    if let Some(auth) = actor_authority {
        builder = builder.header("x-actor-authority", auth);
    }

    let req_body = match body {
        Some(v) => Body::from(v.to_string()),
        None => Body::empty(),
    };

    let req = builder.body(req_body).unwrap();
    let response = app.oneshot(req).await.unwrap();
    let status = response.status();
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let val: Value = if body_bytes.is_empty() {
        json!({})
    } else {
        serde_json::from_slice(&body_bytes).unwrap_or(json!({}))
    };

    (status, val)
}

async fn seed_incident_with_prerequisites(
    pool: &DbPool,
    config: &Arc<Config>,
    raw_signal: &str,
) -> String {
    // 1. Create Incident
    let (status, inc) = send_req(
        pool,
        config,
        "POST",
        "/api/v1/incidents",
        Some(json!({
            "raw_signal": raw_signal,
            "reporter_id": "student-101",
            "location_id": "BLDG-ENG-301",
            "asset_id": "HVAC-UNIT-04"
        })),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let inc_id = inc["id"].as_str().unwrap().to_string();

    // 2. Understand
    let (status, _) = send_req(
        pool,
        config,
        "POST",
        &format!("/api/v1/incidents/{}/understand", inc_id),
        None,
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // 3. Context
    let (status, _) = send_req(
        pool,
        config,
        "POST",
        &format!("/api/v1/incidents/{}/context", inc_id),
        None,
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // 4. Decision
    let (status, _) = send_req(
        pool,
        config,
        "POST",
        &format!("/api/v1/incidents/{}/decision", inc_id),
        None,
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // 5. Policy Evaluation (with Supervisor authority)
    let (status, _) = send_req(
        pool,
        config,
        "POST",
        &format!("/api/v1/incidents/{}/policy-evaluation", inc_id),
        None,
        Some("supervisor-01"),
        Some("SUPERVISOR"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    inc_id
}

async fn create_and_approve_task(
    pool: &DbPool,
    config: &Arc<Config>,
    incident_id: &str,
) -> (String, String) {
    let (status, task_data) = send_req(
        pool,
        config,
        "POST",
        &format!("/api/v1/incidents/{}/task", incident_id),
        Some(json!({})),
        Some("supervisor-01"),
        Some("SUPERVISOR"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let task_id = task_data["id"].as_str().unwrap().to_string();
    let current_status = task_data["status"].as_str().unwrap().to_string();

    if current_status == "pending_approval" {
        let (status, app_data) = send_req(
            pool,
            config,
            "POST",
            &format!("/api/v1/tasks/{}/approve", task_id),
            Some(json!({"comments": "Approved for field execution"})),
            Some("supervisor-01"),
            Some("SUPERVISOR"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        (task_id, app_data["status"].as_str().unwrap().to_string())
    } else {
        (task_id, current_status)
    }
}

#[tokio::test]
async fn test_slice_f_full_e2e_workflow() {
    let (pool, config) = setup_test_db().await;
    let incident_id =
        seed_incident_with_prerequisites(&pool, &config, "Water leak in HVAC room 301").await;

    // Fetch Policy Evaluation
    let (status, pol_data) = send_req(
        &pool,
        &config,
        "GET",
        &format!("/api/v1/incidents/{}/policy-evaluation", incident_id),
        None,
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let pol_result = pol_data["result"].as_str().unwrap().to_string();

    // 1. Create Task
    let (status, task_data) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/incidents/{}/task", incident_id),
        Some(json!({
            "title": "Fix HVAC water leak",
            "description": "Investigate and contain water leak in HVAC room 301"
        })),
        Some("supervisor-01"),
        Some("SUPERVISOR"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let task_id = task_data["id"].as_str().unwrap().to_string();

    // Verify Traceability (INVARIANT 20)
    assert_eq!(task_data["incident_id"].as_str().unwrap(), incident_id);
    assert!(!task_data["policy_evaluation_id"]
        .as_str()
        .unwrap()
        .is_empty());
    assert!(!task_data["decision_id"].as_str().unwrap().is_empty());
    assert!(!task_data["context_id"].as_str().unwrap().is_empty());

    if pol_result == "REQUIRES_APPROVAL" {
        assert_eq!(task_data["status"].as_str().unwrap(), "pending_approval");

        // 2. Approve Task
        let (status, app_data) = send_req(
            &pool,
            &config,
            "POST",
            &format!("/api/v1/tasks/{}/approve", task_id),
            Some(json!({"comments": "Approved for field execution"})),
            Some("supervisor-01"),
            Some("SUPERVISOR"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(app_data["status"].as_str().unwrap(), "open");
        assert_eq!(app_data["approvals"].as_array().unwrap().len(), 1);
    } else {
        assert_eq!(task_data["status"].as_str().unwrap(), "open");
    }

    // 3. Assign Task
    let (status, assign_data) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/tasks/{}/assign", task_id),
        Some(json!({})),
        Some("supervisor-01"),
        Some("SUPERVISOR"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(assign_data["status"].as_str().unwrap(), "assigned");
    let assigned_to = assign_data["assigned_to"].as_str().unwrap().to_string();
    assert!(!assigned_to.is_empty());
    assert_eq!(assign_data["notifications"].as_array().unwrap().len(), 1);

    // 4. Start Task
    let (status, start_data) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/tasks/{}/start", task_id),
        None,
        Some(&assigned_to),
        Some("TECHNICIAN"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(start_data["status"].as_str().unwrap(), "in_progress");
    assert!(start_data["started_at"].as_str().is_some());

    // 5. Submit proof (OpsPilot AI requires a proof photo before closing), then complete.
    for body in [
        json!({"evidence_type": "PHOTO", "file_name": "proof.png", "content_base64": "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg=="}),
        json!({"evidence_type": "NOTE", "notes": "Cleared drain, tested"}),
    ] {
        let (st, _) = send_req(&pool, &config, "POST", &format!("/api/v1/tasks/{}/evidence", task_id),
            Some(body), Some(&assigned_to), Some("TECHNICIAN")).await;
        assert_eq!(st, StatusCode::OK);
    }
    let (status, comp_data) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/tasks/{}/complete", task_id),
        None,
        Some(&assigned_to),
        Some("TECHNICIAN"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        comp_data["status"].as_str().unwrap(),
        "awaiting_verification"
    );
    assert!(comp_data["completed_at"].as_str().is_some());

    // 6. Verify Incident status is NOT closed/resolved (Slice F boundary)
    let (status, inc_check) = send_req(
        &pool,
        &config,
        "GET",
        &format!("/api/v1/incidents/{}", incident_id),
        None,
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_ne!(inc_check["status"].as_str().unwrap(), "resolved");
}

#[tokio::test]
async fn test_invariant_12_prerequisite_missing_cannot_create_task() {
    let (pool, config) = setup_test_db().await;
    let (status, _) = send_req(
        &pool,
        &config,
        "POST",
        "/api/v1/incidents/OP-NONEXISTENT/task",
        Some(json!({})),
        Some("supervisor-01"),
        Some("SUPERVISOR"),
    )
    .await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_invariant_14_unauthorized_actor_cannot_approve_task() {
    let (pool, config) = setup_test_db().await;
    let incident_id =
        seed_incident_with_prerequisites(&pool, &config, "HVAC fan motor failure leak").await;

    let (status, task_data) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/incidents/{}/task", incident_id),
        Some(json!({})),
        Some("supervisor-01"),
        Some("SUPERVISOR"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let task_id = task_data["id"].as_str().unwrap();

    let (status, _) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/tasks/{}/approve", task_id),
        Some(json!({})),
        Some("student-01"),
        Some("STUDENT"),
    )
    .await;

    if task_data["status"].as_str().unwrap() == "pending_approval" {
        assert_eq!(status, StatusCode::FORBIDDEN);
    }
}

#[tokio::test]
async fn test_invariant_15_unauthorized_actor_cannot_assign_task() {
    let (pool, config) = setup_test_db().await;
    let incident_id =
        seed_incident_with_prerequisites(&pool, &config, "HVAC maintenance request leak").await;

    let (task_id, _) = create_and_approve_task(&pool, &config, &incident_id).await;

    let (status, _) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/tasks/{}/assign", &task_id),
        Some(json!({})),
        Some("student-99"),
        Some("STUDENT"),
    )
    .await;

    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_invariant_16_no_skipping_lifecycle_states() {
    let (pool, config) = setup_test_db().await;
    let incident_id =
        seed_incident_with_prerequisites(&pool, &config, "HVAC unit water issue").await;

    let (task_id, _) = create_and_approve_task(&pool, &config, &incident_id).await;

    // Direct attempt to complete without starting or assigning
    let (status, _) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/tasks/{}/complete", &task_id),
        None,
        Some("tech-hvac-01"),
        Some("TECHNICIAN"),
    )
    .await;

    assert_eq!(status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn test_invariant_18_idempotent_task_operations() {
    let (pool, config) = setup_test_db().await;
    let incident_id =
        seed_incident_with_prerequisites(&pool, &config, "HVAC thermostat leak").await;

    let (status1, t1) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/incidents/{}/task", incident_id),
        Some(json!({})),
        Some("supervisor-01"),
        Some("SUPERVISOR"),
    )
    .await;
    assert_eq!(status1, StatusCode::OK);

    let (status2, t2) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/incidents/{}/task", incident_id),
        Some(json!({})),
        Some("supervisor-01"),
        Some("SUPERVISOR"),
    )
    .await;
    assert_eq!(status2, StatusCode::OK);

    assert_eq!(t1["id"], t2["id"]);
}

#[tokio::test]
async fn test_no_eligible_assignee_validation() {
    let (pool, config) = setup_test_db().await;
    let incident_id =
        seed_incident_with_prerequisites(&pool, &config, "HVAC filter check water leak").await;

    let (task_id, _) = create_and_approve_task(&pool, &config, &incident_id).await;

    // Try assigning to an inactive technician
    let (status, _) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/tasks/{}/assign", &task_id),
        Some(json!({
            "assignee_id": "tech-inactive-01"
        })),
        Some("supervisor-01"),
        Some("SUPERVISOR"),
    )
    .await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}
