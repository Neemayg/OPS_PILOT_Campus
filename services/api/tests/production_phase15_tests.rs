use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use hmac::{Hmac, Mac};
use opspilot_api::auth::{create_test_oidc_token, OidcJwtClaims};
use opspilot_api::config::Config;
use opspilot_api::db::init_db;
use opspilot_api::http::create_router;
use serde_json::{json, Value};
use sha2::Sha256;
use std::sync::Arc;
use tower::ServiceExt;

type HmacSha256 = Hmac<Sha256>;

fn setup_oidc_config(auth_mode: &str) -> (Arc<Config>, String, String, String) {
    let mut config = Config::from_env();
    config.auth_mode = auth_mode.to_string();
    config.oidc_issuer = "https://auth.opspilot.internal/realms/opspilot".to_string();
    config.oidc_audience = "opspilot-api".to_string();
    config.oidc_secret = "test-oidc-production-secret-key-12345".to_string();
    config.whatsapp_verify_token = "test-whatsapp-token-abc".to_string();
    config.whatsapp_app_secret = "test-whatsapp-secret-xyz".to_string();

    let secret = config.oidc_secret.clone();
    let issuer = config.oidc_issuer.clone();
    let audience = config.oidc_audience.clone();

    (Arc::new(config), issuer, audience, secret)
}

#[tokio::test]
async fn test_oidc_valid_login() {
    let (config, issuer, audience, secret) = setup_oidc_config("oidc");
    let pool = init_db("sqlite::memory:").await.unwrap();
    let app = create_router(pool, config);

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let claims = OidcJwtClaims {
        sub: "usr-prod-100".to_string(),
        name: Some("Alice Smith".to_string()),
        iss: issuer,
        aud: audience,
        exp: now + 3600,
        nbf: Some(now - 10),
        org_id: Some("org-acme-corp".to_string()),
        organization_id: None,
        role: Some("Engineer".to_string()),
        roles: None,
        team: Some("Facilities".to_string()),
        active: Some(true),
        disabled: Some(false),
        scope: Some("Building 4".to_string()),
        permissions: Some(vec!["incident:read".to_string(), "incident:create".to_string()]),
    };

    let token = create_test_oidc_token(&claims, &secret).unwrap();

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/incidents")
        .header("authorization", format!("Bearer {}", token))
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_oidc_expired_token_rejection() {
    let (config, issuer, audience, secret) = setup_oidc_config("oidc");
    let pool = init_db("sqlite::memory:").await.unwrap();
    let app = create_router(pool, config);

    let claims = OidcJwtClaims {
        sub: "usr-expired-01".to_string(),
        name: Some("Bob Expired".to_string()),
        iss: issuer,
        aud: audience,
        exp: 1000000000, // Expired timestamp in past
        nbf: None,
        org_id: Some("org-acme-corp".to_string()),
        organization_id: None,
        role: Some("Engineer".to_string()),
        roles: None,
        team: None,
        active: Some(true),
        disabled: Some(false),
        scope: None,
        permissions: None,
    };

    let token = create_test_oidc_token(&claims, &secret).unwrap();

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/incidents")
        .header("authorization", format!("Bearer {}", token))
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_oidc_invalid_signature_rejection() {
    let (config, issuer, audience, _secret) = setup_oidc_config("oidc");
    let pool = init_db("sqlite::memory:").await.unwrap();
    let app = create_router(pool, config);

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let claims = OidcJwtClaims {
        sub: "usr-fake-sig".to_string(),
        name: None,
        iss: issuer,
        aud: audience,
        exp: now + 3600,
        nbf: None,
        org_id: Some("org-acme-corp".to_string()),
        organization_id: None,
        role: None,
        roles: None,
        team: None,
        active: Some(true),
        disabled: Some(false),
        scope: None,
        permissions: None,
    };

    // Sign with WRONG secret
    let token = create_test_oidc_token(&claims, "wrong-forged-secret-key").unwrap();

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/incidents")
        .header("authorization", format!("Bearer {}", token))
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_oidc_wrong_issuer_and_audience() {
    let (config, _issuer, audience, secret) = setup_oidc_config("oidc");
    let pool = init_db("sqlite::memory:").await.unwrap();
    let app = create_router(pool, config);

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let claims = OidcJwtClaims {
        sub: "usr-untrusted-iss".to_string(),
        name: None,
        iss: "https://attacker.evil.com/auth".to_string(),
        aud: audience,
        exp: now + 3600,
        nbf: None,
        org_id: Some("org-acme-corp".to_string()),
        organization_id: None,
        role: None,
        roles: None,
        team: None,
        active: Some(true),
        disabled: Some(false),
        scope: None,
        permissions: None,
    };

    let token = create_test_oidc_token(&claims, &secret).unwrap();

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/incidents")
        .header("authorization", format!("Bearer {}", token))
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_oidc_disabled_user_rejection() {
    let (config, issuer, audience, secret) = setup_oidc_config("oidc");
    let pool = init_db("sqlite::memory:").await.unwrap();
    let app = create_router(pool, config);

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let claims = OidcJwtClaims {
        sub: "usr-disabled-99".to_string(),
        name: Some("Disabled User".to_string()),
        iss: issuer,
        aud: audience,
        exp: now + 3600,
        nbf: None,
        org_id: Some("org-acme-corp".to_string()),
        organization_id: None,
        role: None,
        roles: None,
        team: None,
        active: Some(false),
        disabled: Some(true),
        scope: None,
        permissions: None,
    };

    let token = create_test_oidc_token(&claims, &secret).unwrap();

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/incidents")
        .header("authorization", format!("Bearer {}", token))
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_strict_production_no_demo_fallback() {
    let (config, _issuer, _audience, _secret) = setup_oidc_config("oidc");
    let pool = init_db("sqlite::memory:").await.unwrap();
    let app = create_router(pool, config);

    // Attempt request with demo headers without Bearer token
    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/incidents")
        .header("x-actor-role", "Supervisor")
        .header("x-organization-id", "org-demo")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_live_email_ingestion_and_idempotency() {
    let config = Arc::new(Config::from_env());
    let pool = init_db("sqlite::memory:").await.unwrap();
    let msg_id = format!("<20261001.test.{}@customer-domain.com>", uuid::Uuid::new_v4());

    let payload = json!({
        "message_id": msg_id,
        "sender": "facilities-manager@customer.com",
        "recipient": "ops-intake@opspilot.internal",
        "subject": "CRITICAL: Server Room 4 Chiller Alarm Active",
        "body_text": "High temperature alert in Server Room 4. Chiller unit 2 stopped responding.",
        "attachments": [
            {
                "filename": "chiller_log.txt",
                "content_type": "text/plain",
                "size_bytes": 1024,
                "hash_sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
            }
        ],
        "organization_id": "org-customer-prod"
    });

    // 1. First Ingestion
    let app = create_router(pool.clone(), config.clone());
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/ingest/email")
        .header("content-type", "application/json")
        .body(Body::from(payload.to_string()))
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let res: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(res["source"], "EMAIL");
    assert_eq!(res["deduplicated"], false);
    assert_eq!(res["status"], "ACCEPTED");
    let inc_id = res["incident_id"].as_str().unwrap();

    // 2. Replayed Email Duplicate Ingestion
    let app = create_router(pool.clone(), config.clone());
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/ingest/email")
        .header("content-type", "application/json")
        .body(Body::from(payload.to_string()))
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let dup_res: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(dup_res["deduplicated"], true);
    assert_eq!(dup_res["incident_id"].as_str().unwrap(), inc_id);
}

#[tokio::test]
async fn test_whatsapp_webhook_challenge_verification() {
    let (config, _iss, _aud, _sec) = setup_oidc_config("demo");
    let pool = init_db("sqlite::memory:").await.unwrap();
    let app = create_router(pool, config.clone());

    let uri = format!(
        "/api/v1/ingest/whatsapp?hub.mode=subscribe&hub.challenge=CHALLENGE_STRING_123&hub.verify_token={}",
        config.whatsapp_verify_token
    );

    let req = Request::builder().method("GET").uri(uri).body(Body::empty()).unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let challenge_resp = String::from_utf8(body_bytes.to_vec()).unwrap();
    assert_eq!(challenge_resp, "CHALLENGE_STRING_123");
}

#[tokio::test]
async fn test_whatsapp_webhook_ingestion_and_signature() {
    let (config, _iss, _aud, _sec) = setup_oidc_config("demo");
    let pool = init_db("sqlite::memory:").await.unwrap();

    let wamid = format!("wamid.test.{}", uuid::Uuid::new_v4());
    let payload = json!({
        "object": "whatsapp_business_account",
        "entry": [
            {
                "id": "wa-acc-101",
                "changes": [
                    {
                        "field": "messages",
                        "value": {
                            "messaging_product": "whatsapp",
                            "messages": [
                                {
                                    "from": "+15550192834",
                                    "id": wamid,
                                    "timestamp": "1700000000",
                                    "text": {
                                        "body": "Smoke alarm triggered on 3rd floor west wing"
                                    }
                                }
                            ]
                        }
                    }
                ]
            }
        ]
    });

    let body_str = payload.to_string();

    // Calculate HMAC-SHA256 signature
    let mut mac = HmacSha256::new_from_slice(config.whatsapp_app_secret.as_bytes()).unwrap();
    mac.update(body_str.as_bytes());
    let sig_hex = hex::encode(mac.finalize().into_bytes());

    // 1. Initial WhatsApp Webhook Post
    let app = create_router(pool.clone(), config.clone());
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/ingest/whatsapp")
        .header("content-type", "application/json")
        .header("x-hub-signature-256", format!("sha256={}", sig_hex))
        .body(Body::from(body_str.clone()))
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let res: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(res["source"], "WHATSAPP");
    assert_eq!(res["deduplicated"], false);
    let inc_id = res["incident_id"].as_str().unwrap();

    // 2. Duplicate WhatsApp Post
    let app = create_router(pool.clone(), config.clone());
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/ingest/whatsapp")
        .header("content-type", "application/json")
        .header("x-hub-signature-256", format!("sha256={}", sig_hex))
        .body(Body::from(body_str))
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let dup_res: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(dup_res["deduplicated"], true);
    assert_eq!(dup_res["incident_id"].as_str().unwrap(), inc_id);
}

#[tokio::test]
async fn test_intake_metrics_observability_api() {
    let config = Arc::new(Config::from_env());
    let pool = init_db("sqlite::memory:").await.unwrap();
    let app = create_router(pool, config);

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/metrics/intake")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let metrics: Value = serde_json::from_slice(&body_bytes).unwrap();

    assert!(metrics["signals_received"].is_number());
    assert!(metrics["median_time_to_triage_seconds"].is_number());
    assert!(metrics["p95_time_to_triage_seconds"].is_number());
    assert!(metrics["current_intake_errors"].is_array());
}
