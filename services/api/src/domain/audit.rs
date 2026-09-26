use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct AuditEvent {
    pub id: String,
    pub event_type: String,
    pub resource_type: String,
    pub resource_id: String,
    pub actor_id: String,
    pub timestamp: String,
    pub details: String, // JSON string
}

#[derive(Debug, Serialize)]
pub struct AuditEventResponse {
    pub id: String,
    pub event_type: String,
    pub resource_type: String,
    pub resource_id: String,
    pub actor_id: String,
    pub timestamp: String,
    pub details: Value,
}
