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

#[tokio::test]
async fn test_health_check() {
    let config = Arc::new(Config::from_env());
    let db_url = format!("sqlite::memory:");
    let pool = init_db(&db_url).await.unwrap();
    let app = create_router(pool, config);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_slice_a_b_c_d_full_flow() {
    let config = Arc::new(Config::from_env());
    let db_url = format!("sqlite::memory:");
    let pool = init_db(&db_url).await.unwrap();

    // 1. Create Incident (Slice A)
    let app = create_router(pool.clone(), config.clone());
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/incidents")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "raw_signal": "Water leaking from AC unit in Room 204 urgently",
                "reporter_id": "usr-student-01"
            })
            .to_string(),
        ))
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let inc_res: Value = serde_json::from_slice(&body_bytes).unwrap();
    let inc_id = inc_res["id"].as_str().unwrap();
    assert!(inc_id.starts_with("OP-"));
    assert_eq!(inc_res["status"], "reported");

    // 2. Decision Prerequisite Failure Check (Slice D prior to B/C)
    let app = create_router(pool.clone(), config.clone());
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/incidents/{}/decision", inc_id))
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // 3. Gemini Understanding (Slice B)
    let app = create_router(pool.clone(), config.clone());
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/incidents/{}/understand", inc_id))
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let und_res: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(und_res["incident_id"], inc_id);
    assert_eq!(und_res["category_candidate"], "HVAC");

    // 4. OKF Context Engine (Slice C)
    let app = create_router(pool.clone(), config.clone());
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/incidents/{}/context", inc_id))
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let ctx_res: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(ctx_res["incident_id"], inc_id);

    // 5. Laya Decision Engine (Slice D)
    let app = create_router(pool.clone(), config.clone());
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/v1/incidents/{}/decision", inc_id))
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let dec_res: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(dec_res["incident_id"], inc_id);
    // An active AC water leak reported as urgent is HIGH priority.
    assert_eq!(dec_res["recommendation"]["recommended_priority"], "HIGH");
    assert_eq!(dec_res["recommendation"]["recommended_routing"], "HVAC");

    // 6. Verify Incident Status Immutability
    let app = create_router(pool.clone(), config.clone());
    let req = Request::builder()
        .uri(format!("/api/v1/incidents/{}", inc_id))
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(req).await.unwrap();
    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let final_inc: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(final_inc["status"], "reported");
}

async fn call(
    pool: &opspilot_api::db::DbPool,
    config: &Arc<Config>,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let app = create_router(pool.clone(), config.clone());
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json");
    if let Some(t) = token {
        req = req.header("authorization", format!("Bearer {}", t));
    }
    let req = req
        .body(Body::from(body.map(|b| b.to_string()).unwrap_or_default()))
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

/// Regression: a PIN-verified user (no team) must be persisted and resolved
/// from their session, so the pipeline is not denied as REPORTER.
#[tokio::test]
async fn test_pin_login_session_drives_full_pipeline() {
    let config = Arc::new(Config::from_env());
    let pool = init_db("sqlite::memory:").await.unwrap();

    let (st, login) = call(&pool, &config, "POST", "/api/v1/auth/role-verify", None, Some(json!({
        "email": "ravi@college.edu", "role": "SUPERVISOR", "pin": "7385"
    }))).await;
    assert_eq!(st, StatusCode::OK, "{login}");
    let tok = login["session_token"].as_str().unwrap().to_string();

    let (st, me) = call(&pool, &config, "GET", "/api/v1/auth/me", Some(&tok), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(me["role"], "SUPERVISOR");

    let (_, inc) = call(&pool, &config, "POST", "/api/v1/incidents", Some(&tok), Some(json!({
        "raw_signal": "Room 204 ka AC leak kar raha hai, paani gir raha hai"
    }))).await;
    let id = inc["id"].as_str().unwrap().to_string();
    for step in ["understand", "context", "decision"] {
        let (st, body) = call(&pool, &config, "POST", &format!("/api/v1/incidents/{id}/{step}"), Some(&tok), None).await;
        assert_eq!(st, StatusCode::OK, "{step}: {body}");
    }
    let (_, pol) = call(&pool, &config, "POST", &format!("/api/v1/incidents/{id}/policy-evaluation"), Some(&tok), None).await;
    assert_ne!(pol["result"], "DENY", "supervisor session was denied: {pol}");

    let (st, task) = call(&pool, &config, "POST", &format!("/api/v1/incidents/{id}/task"), Some(&tok), Some(json!({}))).await;
    assert_eq!(st, StatusCode::OK, "{task}");
    assert!(task["id"].as_str().is_some());
}

#[tokio::test]
async fn test_unknown_session_token_is_rejected() {
    let config = Arc::new(Config::from_env());
    let pool = init_db("sqlite::memory:").await.unwrap();
    let (st, _) = call(&pool, &config, "GET", "/api/v1/auth/me", Some("sess-does-not-exist"), None).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    let (st, _) = call(&pool, &config, "POST", "/api/v1/tasks/TSK-1/approve", Some("sess-forged"), Some(json!({}))).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
}
