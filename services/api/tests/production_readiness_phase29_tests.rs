use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;

use opspilot_api::{
    config::Config,
    db::init_db,
    http::create_router,
    workflow::job_engine::JobEngine,
};

async fn setup_test_app() -> (axum::Router, opspilot_api::db::DbPool, String) {
    let db_name = format!("file:test_p29_{}?mode=memory&cache=shared", uuid::Uuid::new_v4());
    let pool = init_db(&db_name).await.expect("Failed to init DB");
    let mut config = Config::from_env();
    config.database_url = db_name.clone();
    let router = create_router(pool.clone(), Arc::new(config));

    // Seed admin session
    let now = chrono::Utc::now();
    let exp = now + chrono::Duration::hours(24);
    let session_token = "sess-p29-admin-token";

    sqlx::query(
        "INSERT INTO users (id, name, role, team, scope, is_active, created_at) VALUES (?, ?, ?, ?, ?, 1, ?)"
    )
    .bind("admin-principal")
    .bind("Principal Admin")
    .bind("ADMIN")
    .bind("IT Infrastructure")
    .bind("Main Campus")
    .bind(now.to_rfc3339())
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO user_sessions (token, user_id, role, tenant_id, expires_at) VALUES (?, ?, ?, ?, ?)"
    )
    .bind(session_token)
    .bind("admin-principal")
    .bind("ADMIN")
    .bind("default_org")
    .bind(exp.to_rfc3339())
    .execute(&pool)
    .await
    .unwrap();

    (router, pool, session_token.to_string())
}

#[tokio::test]
async fn test_phase29_health_and_readiness_checks() {
    let (app, _pool, _token) = setup_test_app().await;

    // Liveness
    let req = Request::builder()
        .uri("/api/v1/health/live")
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // Readiness
    let req = Request::builder()
        .uri("/api/v1/health/ready")
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_phase29_campus_hierarchy() {
    let (app, _pool, _token) = setup_test_app().await;

    let req = Request::builder()
        .uri("/api/v1/hierarchy/locations")
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert!(json.get("campuses").is_some());
}

#[tokio::test]
async fn test_phase29_user_provisioning_and_status() {
    let (app, _pool, token) = setup_test_app().await;

    // 1. Provision user
    let provision_payload = json!({
        "id": "reporter-new-prof",
        "name": "Prof. Vikram Seth",
        "email": "vikram@stjude.edu",
        "role": "REPORTER",
        "team": "Electrical Engineering",
        "scope": "Block B"
    });

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/users/provision")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {}", token))
        .body(Body::from(provision_payload.to_string()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // 2. Suspend user status
    let status_payload = json!({ "status": "SUSPENDED" });
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/users/reporter-new-prof/status")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {}", token))
        .body(Body::from(status_payload.to_string()))
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_phase29_admin_integration_control_center() {
    let (app, _pool, token) = setup_test_app().await;

    let req = Request::builder()
        .uri("/api/v1/admin/integrations")
        .header("authorization", format!("Bearer {}", token))
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["identity"]["category"], "IDENTITY");
    assert_eq!(json["equipment"]["status"], "READ_ONLY");
}

#[tokio::test]
async fn test_phase29_audit_and_operational_reporting() {
    let (app, _pool, token) = setup_test_app().await;

    // Audit view
    let req = Request::builder()
        .uri("/api/v1/admin/audit")
        .header("authorization", format!("Bearer {}", token))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // Reports view
    let req = Request::builder()
        .uri("/api/v1/admin/reports")
        .header("authorization", format!("Bearer {}", token))
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_phase29_background_job_engine() {
    let (_app, pool, _token) = setup_test_app().await;

    let job_engine = JobEngine::new(Arc::new(pool));
    let job = job_engine.enqueue_job("SEND_EMAIL", json!({"to": "teacher@stjude.edu"}).to_string().as_str()).await.unwrap();
    assert_eq!(job.job_type, "SEND_EMAIL");

    let processed = job_engine.process_next_job().await.unwrap();
    assert!(processed.is_some());
    let p = processed.unwrap();
    assert_eq!(p.status, opspilot_api::domain::background_job::JobStatus::Completed);
}

#[tokio::test]
async fn test_phase29_onboarding_status_checklist() {
    let (app, _pool, token) = setup_test_app().await;

    let req = Request::builder()
        .uri("/api/v1/admin/onboarding-status")
        .header("authorization", format!("Bearer {}", token))
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["overall_status"], "READY_FOR_PILOT");
}
