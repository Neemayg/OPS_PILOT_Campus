use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct OutcomeRow {
    pub id: String,
    pub incident_id: String,
    pub task_id: String,
    pub verification_id: String,
    pub result: String,
    pub resolution_type: String,
    pub resolved_at: String,
    pub resolution_duration_seconds: Option<i64>,
    pub rework_count: i64,
    pub verification_status: String,
    pub actor_id: String,
    pub actor_role: String,
    pub asset_id: Option<String>,
    pub location_id: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutcomeResponse {
    pub id: String,
    pub incident_id: String,
    pub task_id: String,
    pub verification_id: String,
    pub result: String,
    pub resolution_type: String,
    pub resolved_at: String,
    pub resolution_duration_seconds: Option<i64>,
    pub rework_count: i64,
    pub verification_status: String,
    pub actor_id: String,
    pub actor_role: String,
    pub asset_id: Option<String>,
    pub location_id: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
}

impl From<OutcomeRow> for OutcomeResponse {
    fn from(row: OutcomeRow) -> Self {
        Self {
            id: row.id,
            incident_id: row.incident_id,
            task_id: row.task_id,
            verification_id: row.verification_id,
            result: row.result,
            resolution_type: row.resolution_type,
            resolved_at: row.resolved_at,
            resolution_duration_seconds: row.resolution_duration_seconds,
            rework_count: row.rework_count,
            verification_status: row.verification_status,
            actor_id: row.actor_id,
            actor_role: row.actor_role,
            asset_id: row.asset_id,
            location_id: row.location_id,
            notes: row.notes,
            created_at: row.created_at,
        }
    }
}
