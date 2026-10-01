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
    pub source: String, // e.g. "Webhook", "Email", "Voice", "IoT", "PWA", "CLI"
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

#[derive(Debug, Serialize, Deserialize)]
pub struct SignalDetailResponse {
    pub id: String,
    pub source: String,
    pub source_event_id: String,
    pub raw_content: String,
    pub normalized_payload: Value,
    pub location_id: Option<String>,
    pub asset_id: Option<String>,
    pub entity_resolution_state: String, // "RESOLVED", "AMBIGUOUS", "UNRESOLVED"
    pub status: String,
    pub incident_id: Option<String>,
    pub received_at: String,
}

impl From<IncomingSignalRow> for SignalDetailResponse {
    fn from(row: IncomingSignalRow) -> Self {
        let norm_val: Value = serde_json::from_str(&row.normalized_payload)
            .unwrap_or_else(|_| serde_json::json!({ "raw": row.raw_content }));

        let resolution = if row.location_id.is_some() && row.asset_id.is_some() {
            "RESOLVED".to_string()
        } else if row.location_id.is_some() || row.asset_id.is_some() {
            "AMBIGUOUS".to_string()
        } else {
            "UNRESOLVED".to_string()
        };

        Self {
            id: row.id,
            source: row.source,
            source_event_id: row.source_event_id,
            raw_content: row.raw_content,
            normalized_payload: norm_val,
            location_id: row.location_id,
            asset_id: row.asset_id,
            entity_resolution_state: resolution,
            status: row.status,
            incident_id: row.incident_id,
            received_at: row.received_at,
        }
    }
}
