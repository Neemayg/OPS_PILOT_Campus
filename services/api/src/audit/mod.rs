use crate::db::DbPool;
use crate::errors::AppError;
use chrono::Utc;
use serde_json::Value;
use tracing::info;
use uuid::Uuid;

pub async fn log_audit_event(
    pool: &DbPool,
    event_type: &str,
    resource_type: &str,
    resource_id: &str,
    actor_id: &str,
    details: Value,
) -> Result<(), AppError> {
    let id = format!("aud-{}", Uuid::new_v4().to_string()[..8].to_string());
    let timestamp = Utc::now().to_rfc3339();
    let details_str = serde_json::to_string(&details).unwrap_or_else(|_| "{}".to_string());

    sqlx::query(
        r#"
        INSERT INTO audit_events (id, event_type, resource_type, resource_id, actor_id, timestamp, details)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(event_type)
    .bind(resource_type)
    .bind(resource_id)
    .bind(actor_id)
    .bind(&timestamp)
    .bind(&details_str)
    .execute(pool)
    .await?;

    info!(
        event_id = %id,
        event_type = %event_type,
        resource_id = %resource_id,
        "Logged audit event"
    );

    Ok(())
}

pub async fn log_audit_event_tx<'c, E>(
    executor: E,
    event_type: &str,
    resource_type: &str,
    resource_id: &str,
    actor_id: &str,
    details: Value,
) -> Result<(), AppError>
where
    E: sqlx::Executor<'c, Database = sqlx::Sqlite>,
{
    let id = format!("aud-{}", Uuid::new_v4().to_string()[..8].to_string());
    let timestamp = Utc::now().to_rfc3339();
    let details_str = serde_json::to_string(&details).unwrap_or_else(|_| "{}".to_string());

    sqlx::query(
        r#"
        INSERT INTO audit_events (id, event_type, resource_type, resource_id, actor_id, timestamp, details)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(event_type)
    .bind(resource_type)
    .bind(resource_id)
    .bind(actor_id)
    .bind(&timestamp)
    .bind(&details_str)
    .execute(executor)
    .await?;

    info!(
        event_id = %id,
        event_type = %event_type,
        resource_id = %resource_id,
        "Logged audit event (tx)"
    );

    Ok(())
}

