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

async fn seed_task_awaiting_verification(
    pool: &DbPool,
    config: &Arc<Config>,
    raw_signal: &str,
) -> (String, String) {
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
    send_req(
        pool,
        config,
        "POST",
        &format!("/api/v1/incidents/{}/understand", inc_id),
        None,
        None,
        None,
    )
    .await;

    // 3. Context
    send_req(
        pool,
        config,
        "POST",
        &format!("/api/v1/incidents/{}/context", inc_id),
        None,
        None,
        None,
    )
    .await;

    // 4. Decision
    send_req(
        pool,
        config,
        "POST",
        &format!("/api/v1/incidents/{}/decision", inc_id),
        None,
        None,
        None,
    )
    .await;

    // 5. Policy Evaluation
    send_req(
        pool,
        config,
        "POST",
        &format!("/api/v1/incidents/{}/policy-evaluation", inc_id),
        None,
        Some("supervisor-01"),
        Some("SUPERVISOR"),
    )
    .await;

    // 6. Create Task
    let (status, task_data) = send_req(
        pool,
        config,
        "POST",
        &format!("/api/v1/incidents/{}/task", inc_id),
        Some(json!({})),
        Some("supervisor-01"),
        Some("SUPERVISOR"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let task_id = task_data["id"].as_str().unwrap().to_string();

    if task_data["status"].as_str().unwrap() == "pending_approval" {
        send_req(
            pool,
            config,
            "POST",
            &format!("/api/v1/tasks/{}/approve", task_id),
            Some(json!({"comments": "Approved"})),
            Some("supervisor-01"),
            Some("SUPERVISOR"),
        )
        .await;
    }

    // 7. Assign Task
    let (status, assign_data) = send_req(
        pool,
        config,
        "POST",
        &format!("/api/v1/tasks/{}/assign", task_id),
        Some(json!({})),
        Some("supervisor-01"),
        Some("SUPERVISOR"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let assigned_to = assign_data["assigned_to"].as_str().unwrap().to_string();

    // 8. Start Task
    send_req(
        pool,
        config,
        "POST",
        &format!("/api/v1/tasks/{}/start", task_id),
        None,
        Some(&assigned_to),
        Some("TECHNICIAN"),
    )
    .await;

    // 9. Complete Task -> status awaiting_verification
    send_req(
        pool,
        config,
        "POST",
        &format!("/api/v1/tasks/{}/complete", task_id),
        None,
        Some(&assigned_to),
        Some("TECHNICIAN"),
    )
    .await;

    (inc_id, task_id)
}

#[tokio::test]
async fn test_slice_g_full_verification_and_resolution_flow() {
    let (pool, config) = setup_test_db().await;
    let (incident_id, task_id) =
        seed_task_awaiting_verification(&pool, &config, "Water leak in HVAC room 301").await;

    // 1. Submit Photo Evidence
    let dummy_img_b64 = base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        b"dummy_jpeg_image_bytes_hvac_repair",
    );
    let (status, ev1) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/tasks/{}/evidence", task_id),
        Some(json!({
            "evidence_type": "PHOTO",
            "filename": "repair_after.jpg",
            "mime_type": "image/jpeg",
            "content_base64": dummy_img_b64
        })),
        Some("tech-hvac-01"),
        Some("TECHNICIAN"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let ev1_id = ev1["id"].as_str().unwrap().to_string();
    assert_eq!(ev1["evidence_type"].as_str().unwrap(), "PHOTO");
    assert!(ev1["analysis"].is_object());

    // 2. Submit Checklist Evidence
    let (status, ev2) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/tasks/{}/evidence", task_id),
        Some(json!({
            "evidence_type": "CHECKLIST",
            "metadata": {
                "checklist_id": "SOP-HVAC-04-CHECK",
                "items": [
                    { "id": "drain-cleared", "label": "Drain line cleared", "required": true, "completed": true },
                    { "id": "unit-tested", "label": "Unit tested", "required": true, "completed": true },
                    { "id": "area-safe", "label": "Area dry", "required": true, "completed": true }
                ]
            }
        })),
        Some("tech-hvac-01"),
        Some("TECHNICIAN"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ev2["evidence_type"].as_str().unwrap(), "CHECKLIST");

    // 3. Evaluate Verification
    let (status, vrf_eval) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/tasks/{}/verification", task_id),
        None,
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(vrf_eval["result"].as_str().unwrap(), "READY_FOR_APPROVAL");

    // 4. Verify Task Approval by Supervisor
    let (status, verified_task) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/tasks/{}/verify", task_id),
        Some(json!({
            "comments": "Work verified by Supervisor. Drainage clear and tested."
        })),
        Some("supervisor-01"),
        Some("SUPERVISOR"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(verified_task["status"].as_str().unwrap(), "verified");

    // 5. Verify Linked Incident is NOW RESOLVED (Resolution Gate)
    let (status, inc_data) = send_req(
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
    assert_eq!(inc_data["status"].as_str().unwrap(), "resolved");
}

#[tokio::test]
async fn test_incomplete_evidence_verification() {
    let (pool, config) = setup_test_db().await;
    let (_, task_id) =
        seed_task_awaiting_verification(&pool, &config, "HVAC fan motor check water leak").await;

    // Evaluate verification with NO evidence submitted
    let (status, vrf_eval) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/tasks/{}/verification", task_id),
        None,
        None,
        None,
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(vrf_eval["result"].as_str().unwrap(), "EVIDENCE_INCOMPLETE");

    // Attempt to approve verification on incomplete evidence -> rejected
    let (status, _) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/tasks/{}/verify", task_id),
        Some(json!({})),
        Some("supervisor-01"),
        Some("SUPERVISOR"),
    )
    .await;

    assert_eq!(status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn test_contradictory_evidence_rework_flow() {
    let (pool, config) = setup_test_db().await;
    let (incident_id, task_id) =
        seed_task_awaiting_verification(&pool, &config, "HVAC water leak in room 102").await;

    // Submit evidence with contradictory note metadata ("wet and dry")
    let (status, _) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/tasks/{}/evidence", task_id),
        Some(json!({
            "evidence_type": "PHOTO",
            "filename": "photo_wet.jpg",
            "mime_type": "image/jpeg",
            "note_text": "wet and dry moisture residual leak"
        })),
        Some("tech-hvac-01"),
        Some("TECHNICIAN"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // Evaluate verification -> REWORK_REQUIRED
    let (status, vrf_eval) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/tasks/{}/verification", task_id),
        None,
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(vrf_eval["result"].as_str().unwrap(), "REWORK_REQUIRED");

    // Supervisor requests rework
    let (status, rework_task) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/tasks/{}/rework", task_id),
        Some(json!({
            "reason": "Photo analysis detected residual moisture. Clean area completely."
        })),
        Some("supervisor-01"),
        Some("SUPERVISOR"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(rework_task["status"].as_str().unwrap(), "in_progress");

    // Incident remains unresolved
    let (status, inc_data) = send_req(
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
    assert_ne!(inc_data["status"].as_str().unwrap(), "resolved");
}

#[tokio::test]
async fn test_unauthorized_verifier_rejection() {
    let (pool, config) = setup_test_db().await;
    let (_, task_id) =
        seed_task_awaiting_verification(&pool, &config, "HVAC filter replacement leak").await;

    // Student attempting to verify task
    let (status, _) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/tasks/{}/verify", task_id),
        Some(json!({})),
        Some("student-99"),
        Some("STUDENT"),
    )
    .await;

    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_file_upload_mime_validation() {
    let (pool, config) = setup_test_db().await;
    let (_, task_id) =
        seed_task_awaiting_verification(&pool, &config, "HVAC maintenance leak").await;

    // Upload unsupported MIME type
    let (status, _) = send_req(
        &pool,
        &config,
        "POST",
        &format!("/api/v1/tasks/{}/evidence", task_id),
        Some(json!({
            "evidence_type": "PHOTO",
            "filename": "malicious.exe",
            "mime_type": "application/x-msdownload",
            "note_text": "executable"
        })),
        Some("tech-hvac-01"),
        Some("TECHNICIAN"),
    )
    .await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
}
