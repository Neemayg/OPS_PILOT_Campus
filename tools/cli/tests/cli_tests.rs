use opspilot::api::client::ApiClient;
use opspilot::commands::*;
use opspilot_api::config::Config;
use opspilot_api::db::init_db;
use opspilot_api::http::create_router;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;

async fn spawn_test_server() -> String {
    let pool = init_db("sqlite::memory:").await.unwrap();
    let config = Arc::new(Config {
        database_url: "sqlite::memory:".to_string(),
        host: "127.0.0.1".to_string(),
        port: 0,
        gemini_api_key: "test_key".to_string(),
        gemini_model: "gemini-2.5-flash".to_string(),
        gemini_project_ids: vec!["opspilot-test".to_string()],
        laya_service_url: "http://localhost:8001".to_string(),
        knowledge_base_dir: "/tmp/opspilot_test_uploads".to_string(),
    });

    let router = create_router(pool, config);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();

    tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });

    format!("http://{}", addr)
}

#[tokio::test]
async fn test_cli_full_end_to_end_and_commands() {
    let server_url = spawn_test_server().await;

    let client = ApiClient::with_url(&server_url);
    assert_eq!(client.base_url(), server_url);

    // 1. Status command
    let health = client.get_health().await.expect("Health check failed");
    assert_eq!(health.status, "ok");

    // 2. Incident commands
    let inc = client
        .create_incident("Water leak reported in Science Hall Room 204", Some("user-01"), Some("LOC-204"), Some("AST-HVAC-204"))
        .await
        .expect("Create incident failed");

    assert_eq!(inc.status, "reported");
    let inc_id = inc.id.clone();

    let inc_fetched = client.get_incident(&inc_id).await.expect("Get incident failed");
    assert_eq!(inc_fetched.id, inc_id);

    let incidents = client.list_incidents().await.expect("List incidents failed");
    assert!(!incidents.is_empty());

    // 3. Understand command
    let und = client.understand_incident(&inc_id).await.expect("Understand failed");
    assert_eq!(und.incident_id, inc_id);

    // 4. Context command
    let ctx = client.get_context(&inc_id).await.expect("Context failed");
    assert_eq!(ctx.incident_id, inc_id);

    // 5. Decision command
    let dec = client.get_decision(&inc_id).await.expect("Decision failed");
    assert_eq!(dec.incident_id, inc_id);

    // 6. Policy command
    let pol = client.get_policy_evaluation(&inc_id).await.expect("Policy failed");
    assert_eq!(pol.incident_id, inc_id);

    // 7. Task commands
    let task = client.create_task(&inc_id, Some("Repair AC Leak"), Some("Clear drain line")).await.expect("Create task failed");
    let task_id = task.id.clone();

    if task.status == "pending_approval" {
        let app_task = client.approve_task(&task_id, Some("Approved for field execution")).await.expect("Approve task failed");
        assert_eq!(app_task.status, "open");
    }

    let ass_task = client.assign_task(&task_id, "tech-hvac-01").await.expect("Assign task failed");
    assert_eq!(ass_task.assigned_to.as_deref(), Some("tech-hvac-01"));

    let start_task = client.start_task(&task_id, Some("tech-hvac-01")).await.expect("Start task failed");
    assert_eq!(start_task.status, "in_progress");

    // 8. Evidence commands
    let ev = client
        .upload_evidence(
            &task_id,
            "PHOTO",
            Some("ac_fix.jpg"),
            Some("image/jpeg"),
            Some("ZmFrZS1qcGVnLWJpbmFyeS1jb250ZW50"),
            Some(serde_json::json!({"checklist": {"drain-cleared": true}})),
            Some("tech-hvac-01"),
        )
        .await
        .expect("Upload evidence failed");
    assert_eq!(ev.task_id, task_id);

    let ev_list = client.list_evidence(&task_id).await.expect("List evidence failed");
    assert_eq!(ev_list.len(), 1);

    // 9. Complete & Verify commands
    let comp_task = client.complete_task(&task_id, Some("tech-hvac-01")).await.expect("Complete task failed");
    assert_eq!(comp_task.status, "awaiting_verification");

    let ver_eval = client.evaluate_verification(&task_id).await.expect("Verification eval failed");
    assert_eq!(ver_eval.task_id, task_id);

    let ver_task = client.verify_task(&task_id, Some("Supervisor signoff verified")).await.expect("Verify task failed");
    assert_eq!(ver_task.status, "verified");

    // 10. Outcome, Replay & Memory commands
    let outcome = client.get_outcome_by_incident(&inc_id).await.expect("Outcome failed");
    assert_eq!(outcome.incident_id, inc_id);
    assert_eq!(outcome.verification_status, "VERIFIED");

    let replay = client.get_replay(&inc_id).await.expect("Replay failed");
    assert_eq!(replay.incident_id, inc_id);
    assert_eq!(replay.current_state, "resolved");
    assert!(replay.events.len() >= 8);

    let asset_mem = client.get_asset_history("AST-HVAC-204").await.expect("Asset memory failed");
    assert_eq!(asset_mem.asset_id, "AST-HVAC-204");

    let loc_mem = client.get_location_history("LOC-204").await.expect("Location memory failed");
    assert_eq!(loc_mem.location_id, "LOC-204");

    let metrics = client.get_metrics(None, None, None, None).await.expect("Metrics failed");
    assert_eq!(metrics.period, "all_time");

    // 11. Test opspilot demo command execution
    demo::run(&client).await.expect("CLI demo command failed");

    // 12. Test opspilot demo reset
    demo::reset(&client).await.expect("CLI demo reset failed");
}

#[tokio::test]
async fn test_cli_error_handling_mappings() {
    let server_url = spawn_test_server().await;
    let client = ApiClient::with_url(&server_url);

    // 404 test
    let err_404 = client.get_incident("OP-NONEXISTENT-999").await.unwrap_err();
    assert!(err_404.contains("Not found (404)"));

    // 409 test (Assign task on non-existent task or terminal state)
    let err_task_404 = client.assign_task("TSK-NONEXISTENT", "tech-hvac-01").await.unwrap_err();
    assert!(err_task_404.contains("404"));
}
