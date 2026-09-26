use crate::config::Config;
use crate::db::DbPool;
use crate::errors::AppError;
use axum::{extract::State, Json};
use serde_json::{json, Value};
use std::sync::Arc;
use tracing::info;

pub async fn reset_demo_data(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Value>, AppError> {
    info!("Resetting demo environment database state...");

    let mut tx = pool.begin().await?;

    sqlx::query("DELETE FROM audit_events")
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM outcomes")
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM verifications")
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM evidence_analyses")
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM evidence")
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM task_notifications")
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM task_approvals")
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM tasks").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM incident_policy_evaluations")
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM incident_decisions")
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM incident_contexts")
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM incident_understandings")
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM incidents")
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    info!("Demo environment successfully reset");

    Ok(Json(json!({
        "status": "ok",
        "message": "Demo environment database state reset successfully",
        "environment": "demo_development"
    })))
}
