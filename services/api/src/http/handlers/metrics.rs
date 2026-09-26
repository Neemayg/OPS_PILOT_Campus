use crate::config::Config;
use crate::db::DbPool;
use crate::domain::metrics::OperationsMetricsResponse;
use crate::errors::AppError;
use crate::workflow::metrics_service::MetricsService;
use axum::{
    extract::{Query, State},
    Json,
};
use serde::Deserialize;
use std::sync::Arc;

#[derive(Debug, Deserialize)]
pub struct MetricsQuery {
    pub from_date: Option<String>,
    pub to_date: Option<String>,
    pub location_id: Option<String>,
    pub asset_id: Option<String>,
}

pub async fn get_operations_metrics(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Query(query): Query<MetricsQuery>,
) -> Result<Json<OperationsMetricsResponse>, AppError> {
    let resp = MetricsService::get_operations_metrics(
        &pool,
        query.from_date.as_deref(),
        query.to_date.as_deref(),
        query.location_id.as_deref(),
        query.asset_id.as_deref(),
    )
    .await?;
    Ok(Json(resp))
}
