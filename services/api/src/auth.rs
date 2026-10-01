use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{header, request::Parts, StatusCode},
};
use serde::{Deserialize, Serialize};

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

#[async_trait]
impl<S> FromRequestParts<S> for AuthenticatedActor
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, String);

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let org_id = parts
            .headers
            .get("x-organization-id")
            .and_then(|h| h.to_str().ok())
            .unwrap_or("org-demo")
            .to_string();

        let actor_id = parts
            .headers
            .get("x-actor-id")
            .and_then(|h| h.to_str().ok())
            .unwrap_or_else(|| {
                parts
                    .headers
                    .get(header::AUTHORIZATION)
                    .and_then(|h| h.to_str().ok())
                    .and_then(|auth| auth.strip_prefix("Bearer "))
                    .unwrap_or("usr-demo-01")
            })
            .to_string();

        let role = parts
            .headers
            .get("x-actor-role")
            .and_then(|h| h.to_str().ok())
            .unwrap_or("Supervisor")
            .to_string();

        let team = parts
            .headers
            .get("x-actor-team")
            .and_then(|h| h.to_str().ok())
            .unwrap_or("HVAC Maintenance")
            .to_string();

        Ok(AuthenticatedActor {
            user_id: actor_id.clone(),
            name: actor_id,
            role,
            team,
            organization_id: org_id,
            scope: "Block B".to_string(),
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
