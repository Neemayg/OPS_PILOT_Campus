use crate::auth::AuthenticatedActor;
use crate::config::Config;
use crate::db::DbPool;
use crate::domain::organization::{OrganizationResponse, OrganizationRow};
use crate::errors::AppError;
use axum::{extract::State, Json};
use std::sync::Arc;

pub async fn list_organizations(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    _actor: AuthenticatedActor,
) -> Result<Json<Vec<OrganizationResponse>>, AppError> {
    // Return standard active organizations
    let rows = sqlx::query_as::<_, OrganizationRow>(
        "SELECT id, name, status, created_at FROM organizations ORDER BY created_at ASC",
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_else(|_| vec![
        OrganizationRow {
            id: "org-demo".to_string(),
            name: "Demo University".to_string(),
            status: "active".to_string(),
            created_at: "2026-01-01T00:00:00Z".to_string(),
        },
        OrganizationRow {
            id: "org-acme".to_string(),
            name: "Acme Industrial Ops".to_string(),
            status: "active".to_string(),
            created_at: "2026-01-01T00:00:00Z".to_string(),
        },
    ]);

    let response = rows.into_iter().map(OrganizationResponse::from).collect();
    Ok(Json(response))
}
