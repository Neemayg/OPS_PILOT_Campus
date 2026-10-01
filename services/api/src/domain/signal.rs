use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct IncomingSignalRow {
    pub id: String,
    pub source: String,
    pub source_event_id: String,
    pub raw_content: String,
    pub normalized_payload: String,
    pub location_id: Option<String>,
    pub asset_id: Option<String>,
    pub status: String,
    pub incident_id: Option<String>,
    pub received_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WebhookIngestRequest {
    pub source: String,
    pub source_event_id: String,
    pub raw_content: String,
    pub location_id: Option<String>,
    pub asset_id: Option<String>,
    pub reporter_id: Option<String>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CanonicalSignalResponse {
    pub signal_id: String,
    pub source: String,
    pub source_event_id: String,
    pub status: String,
    pub incident_id: Option<String>,
    pub deduplicated: bool,
    pub received_at: String,
}
