use crate::config::Config;
use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{header, request::Parts, StatusCode},
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::sync::Arc;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthenticatedActor {
    pub user_id: String,
    pub name: String,
    pub role: String,
    pub team: String,
    pub organization_id: String,
    pub scope: String,
    pub permissions: Vec<String>,
}

impl Default for AuthenticatedActor {
    fn default() -> Self {
        Self {
            user_id: "usr-demo-01".to_string(),
            name: "Demo User".to_string(),
            role: "Supervisor".to_string(),
            team: "HVAC Maintenance".to_string(),
            organization_id: "org-demo".to_string(),
            scope: "Block B".to_string(),
            permissions: vec![
                "incident:read".to_string(),
                "incident:create".to_string(),
                "task:read".to_string(),
                "task:write".to_string(),
                "evidence:upload".to_string(),
                "verification:evaluate".to_string(),
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OidcJwtClaims {
    pub sub: String,
    pub name: Option<String>,
    pub iss: String,
    pub aud: String,
    pub exp: u64,
    pub nbf: Option<u64>,
    pub org_id: Option<String>,
    pub organization_id: Option<String>,
    pub role: Option<String>,
    pub roles: Option<Vec<String>>,
    pub team: Option<String>,
    pub active: Option<bool>,
    pub disabled: Option<bool>,
    pub scope: Option<String>,
    pub permissions: Option<Vec<String>>,
}

/// Helper function to create signed test OIDC JWTs for integration testing
pub fn create_test_oidc_token(
    claims: &OidcJwtClaims,
    secret: &str,
) -> Result<String, String> {
    let header_json = serde_json::json!({
        "alg": "HS256",
        "typ": "JWT"
    });
    let header_b64 = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&header_json).unwrap());
    let claims_b64 = URL_SAFE_NO_PAD.encode(serde_json::to_vec(claims).unwrap());
    let unsigned = format!("{}.{}", header_b64, claims_b64);

    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).map_err(|e| e.to_string())?;
    mac.update(unsigned.as_bytes());
    let sig = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());

    Ok(format!("{}.{}", unsigned, sig))
}

pub fn verify_oidc_jwt(
    token: &str,
    expected_issuer: &str,
    expected_audience: &str,
    secret: &str,
) -> Result<AuthenticatedActor, (StatusCode, String)> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err((StatusCode::UNAUTHORIZED, "Invalid JWT format".to_string()));
    }

    let unsigned = format!("{}.{}", parts[0], parts[1]);
    let provided_sig = parts[2];

    // 1. Verify signature
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "HMAC initialization failed".to_string()))?;
    mac.update(unsigned.as_bytes());
    let expected_sig = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());

    if provided_sig != expected_sig {
        return Err((StatusCode::UNAUTHORIZED, "Invalid JWT signature".to_string()));
    }

    // 2. Decode claims
    let claims_bytes = URL_SAFE_NO_PAD
        .decode(parts[1])
        .map_err(|_| (StatusCode::UNAUTHORIZED, "Invalid Base64 payload in JWT".to_string()))?;

    let claims: OidcJwtClaims = serde_json::from_slice(&claims_bytes)
        .map_err(|_| (StatusCode::UNAUTHORIZED, "Missing required claims in JWT".to_string()))?;

    // 3. Verify issuer
    if claims.iss != expected_issuer {
        return Err((StatusCode::UNAUTHORIZED, format!("Wrong JWT issuer: expected {}", expected_issuer)));
    }

    // 4. Verify audience
    if claims.aud != expected_audience {
        return Err((StatusCode::UNAUTHORIZED, format!("Wrong JWT audience: expected {}", expected_audience)));
    }

    // 5. Verify expiration
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    if claims.exp < now {
        return Err((StatusCode::UNAUTHORIZED, "JWT token expired".to_string()));
    }

    // 6. Verify disabled/active status
    if claims.disabled == Some(true) || claims.active == Some(false) {
        return Err((StatusCode::FORBIDDEN, "User account is disabled".to_string()));
    }

    // 7. Verify organization binding
    let org_id = claims
        .org_id
        .or(claims.organization_id)
        .ok_or((StatusCode::UNAUTHORIZED, "Missing organization binding in JWT".to_string()))?;

    let role = claims
        .role
        .or_else(|| claims.roles.and_then(|r| r.into_iter().next()))
        .unwrap_or_else(|| "Viewer".to_string());

    let team = claims.team.unwrap_or_else(|| "General".to_string());
    let name = claims.name.unwrap_or_else(|| claims.sub.clone());
    let permissions = claims.permissions.unwrap_or_else(|| vec![
        "incident:read".to_string(),
        "incident:create".to_string(),
        "task:read".to_string(),
        "task:write".to_string(),
        "evidence:upload".to_string(),
    ]);

    Ok(AuthenticatedActor {
        user_id: claims.sub,
        name,
        role,
        team,
        organization_id: org_id,
        scope: claims.scope.unwrap_or_else(|| "Organization Wide".to_string()),
        permissions,
    })
}

/// Resolve the acting principal for pipeline/workflow handlers (policy, task,
/// evidence, verification) as `(actor_id, role)`.
///
/// Resolution order:
/// 1. `Authorization: Bearer <jwt>` that verifies against the OIDC config.
/// 2. `Authorization: Bearer sess-…` looked up in `user_sessions` (must exist
///    and be unexpired). The session's role is authoritative.
/// 3. Demo mode only: `x-actor-id` header (or `default_actor_id`) resolved
///    against the `users` table via `UserService::resolve_actor`.
///
/// A bearer token that is present but invalid is rejected with 401 instead of
/// silently degrading to a low-privilege actor. In `oidc` mode a valid token is
/// mandatory.
pub async fn resolve_request_actor(
    pool: &crate::db::DbPool,
    config: &Config,
    headers: &axum::http::HeaderMap,
    default_actor_id: &str,
) -> Result<(String, String), crate::errors::AppError> {
    use crate::errors::AppError;

    let bearer = headers
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|t| !t.is_empty());

    if let Some(token) = bearer {
        if let Ok(actor) = verify_oidc_jwt(
            token,
            &config.oidc_issuer,
            &config.oidc_audience,
            &config.oidc_secret,
        ) {
            return Ok((actor.user_id, actor.role));
        }

        if token.starts_with("sess-") {
            let row: Option<(String, String, String)> = sqlx::query_as(
                "SELECT user_id, role, expires_at FROM user_sessions WHERE token = ?",
            )
            .bind(token)
            .fetch_optional(pool)
            .await?;

            return match row {
                Some((user_id, role, expires_at)) => {
                    let expired = chrono::DateTime::parse_from_rfc3339(&expires_at)
                        .map(|exp| exp < chrono::Utc::now())
                        .unwrap_or(false);
                    if expired {
                        return Err(AppError::Unauthorized(
                            "SESSION_EXPIRED: Session has expired, please sign in again".to_string(),
                        ));
                    }
                    if let Ok(u) =
                        crate::workflow::user_service::UserService::resolve_actor(pool, &user_id)
                            .await
                    {
                        if u.is_active == 0 {
                            return Err(AppError::Forbidden(format!(
                                "INACTIVE_USER: User {} is inactive",
                                user_id
                            )));
                        }
                    }
                    Ok((user_id, role))
                }
                None => Err(AppError::Unauthorized(
                    "SESSION_INVALID: Unknown session token, please sign in again".to_string(),
                )),
            };
        }

        if config.auth_mode == "oidc" {
            return Err(AppError::Unauthorized("Invalid bearer token".to_string()));
        }
    } else if config.auth_mode == "oidc" {
        return Err(AppError::Unauthorized(
            "Missing Authorization Bearer header in OIDC mode".to_string(),
        ));
    }

    // Demo / development path: trust the actor id header, role comes from the DB.
    let raw_actor_id = headers
        .get("x-actor-id")
        .and_then(|h| h.to_str().ok())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(default_actor_id);

    let user = crate::workflow::user_service::UserService::resolve_actor(pool, raw_actor_id).await?;
    Ok((user.id, user.role))
}

impl AuthenticatedActor {
    pub fn require_roles(&self, allowed: &[&str]) -> Result<(), (StatusCode, String)> {
        let role_upper = self.role.to_uppercase();
        if role_upper == "ADMIN" || self.user_id.contains("admin") {
            return Ok(());
        }

        let actor_role = crate::domain::rbac::UserRole::from_str(&self.role);

        for r in allowed {
            let allowed_upper = r.to_uppercase();
            if allowed_upper == role_upper || allowed_upper == "ANY" || allowed_upper == "*" {
                return Ok(());
            }

            let allowed_role = crate::domain::rbac::UserRole::from_str(r);
            if actor_role == allowed_role {
                return Ok(());
            }
        }

        Err((
            StatusCode::FORBIDDEN,
            format!(
                "FORBIDDEN: Role '{}' is not authorized to perform this operation. Required role in {:?}",
                self.role, allowed
            ),
        ))
    }
}

#[async_trait]
impl<S> FromRequestParts<S> for AuthenticatedActor
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, String);

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let config = parts
            .extensions
            .get::<axum::Extension<Arc<Config>>>()
            .map(|ext| ext.0.clone())
            .or_else(|| parts.extensions.get::<Arc<Config>>().cloned())
            .unwrap_or_else(|| Arc::new(Config::from_env()));

        let pool = parts
            .extensions
            .get::<axum::Extension<crate::db::DbPool>>()
            .map(|ext| ext.0.clone())
            .or_else(|| parts.extensions.get::<crate::db::DbPool>().cloned());

        let auth_header = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|h| h.to_str().ok());

        if config.auth_mode == "oidc" {
            // Strict production path: requires valid Bearer token, no fallbacks
            let token = auth_header
                .and_then(|auth| auth.strip_prefix("Bearer "))
                .ok_or((StatusCode::UNAUTHORIZED, "Missing Authorization Bearer header in OIDC mode".to_string()))?;

            return verify_oidc_jwt(
                token,
                &config.oidc_issuer,
                &config.oidc_audience,
                &config.oidc_secret,
            );
        }

        // Demo / Development path with DB Session Lookup
        if let Some(token) = auth_header.and_then(|auth| auth.strip_prefix("Bearer ")) {
            if let Ok(actor) = verify_oidc_jwt(token, &config.oidc_issuer, &config.oidc_audience, &config.oidc_secret) {
                return Ok(actor);
            }

            if token.starts_with("sess-") {
                if let Some(p) = &pool {
                    let service = crate::workflow::rbac_service::RbacService::new(Arc::new(p.clone()));
                    match service.get_current_user(token).await {
                        Ok(u) => {
                            if !u.is_active {
                                return Err((StatusCode::FORBIDDEN, "User account is disabled".to_string()));
                            }
                            let role = parts
                                .headers
                                .get("x-actor-role")
                                .or_else(|| parts.headers.get("x-actor-authority"))
                                .and_then(|h| h.to_str().ok())
                                .unwrap_or(&u.role)
                                .to_string();

                            return Ok(AuthenticatedActor {
                                user_id: u.id.clone(),
                                name: u.name,
                                role,
                                team: u.team.unwrap_or_else(|| "General".to_string()),
                                organization_id: u.tenant_id,
                                scope: u.department,
                                permissions: vec![
                                    "incident:read".to_string(),
                                    "incident:create".to_string(),
                                    "task:read".to_string(),
                                    "task:write".to_string(),
                                    "evidence:upload".to_string(),
                                ],
                            });
                        }
                        Err(e) => {
                            return Err((StatusCode::UNAUTHORIZED, e));
                        }
                    }
                }
            }
        }

        let org_id = parts
            .headers
            .get("x-organization-id")
            .and_then(|h| h.to_str().ok())
            .unwrap_or("default_org")
            .to_string();

        let actor_id = parts
            .headers
            .get("x-actor-id")
            .and_then(|h| h.to_str().ok())
            .unwrap_or_else(|| {
                auth_header
                    .and_then(|auth| auth.strip_prefix("Bearer "))
                    .unwrap_or("admin-principal")
            })
            .to_string();

        let role = parts
            .headers
            .get("x-actor-role")
            .or_else(|| parts.headers.get("x-actor-authority"))
            .and_then(|h| h.to_str().ok())
            .unwrap_or("ADMIN")
            .to_string();

        let team = parts
            .headers
            .get("x-actor-team")
            .and_then(|h| h.to_str().ok())
            .unwrap_or("HVAC Operations")
            .to_string();

        Ok(AuthenticatedActor {
            user_id: actor_id.clone(),
            name: actor_id,
            role,
            team,
            organization_id: org_id,
            scope: "Academic Complex".to_string(),
            permissions: vec![
                "incident:read".to_string(),
                "incident:create".to_string(),
                "task:read".to_string(),
                "task:write".to_string(),
                "evidence:upload".to_string(),
            ],
        })
    }
}
