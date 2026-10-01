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
    assert_eq!(dec_res["recommendation"]["recommended_priority"], "NORMAL");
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
