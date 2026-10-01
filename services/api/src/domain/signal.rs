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
    pub source: String, // e.g. "Webhook", "Email", "WhatsApp", "Voice", "IoT", "PWA", "CLI"
    pub source_event_id: String,
    pub raw_content: String,
    pub location_id: Option<String>,
    pub asset_id: Option<String>,
    pub reporter_id: Option<String>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EmailAttachmentMetadata {
    pub filename: String,
    pub content_type: String,
    pub size_bytes: u64,
    pub hash_sha256: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EmailIngestRequest {
    pub message_id: String,
    pub sender: String,
    pub recipient: String,
    pub subject: String,
    pub body_text: String,
    pub body_html: Option<String>,
    pub received_at: Option<String>,
    pub thread_id: Option<String>,
    pub attachments: Option<Vec<EmailAttachmentMetadata>>,
    pub organization_id: Option<String>,
    pub location_id: Option<String>,
    pub asset_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WhatsAppVerificationQuery {
    #[serde(rename = "hub.mode")]
    pub mode: Option<String>,
    #[serde(rename = "hub.challenge")]
    pub challenge: Option<String>,
    #[serde(rename = "hub.verify_token")]
    pub verify_token: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WhatsAppMediaRef {
    pub id: String,
    pub mime_type: Option<String>,
    pub sha256: Option<String>,
    pub filename: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WhatsAppMessageItem {
    pub from: String,
    pub id: String, // wamid
    pub timestamp: String,
    pub text: Option<Value>, // { body: "..." }
    pub image: Option<WhatsAppMediaRef>,
    pub document: Option<WhatsAppMediaRef>,
    pub audio: Option<WhatsAppMediaRef>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WhatsAppValue {
    pub messaging_product: Option<String>,
    pub metadata: Option<Value>,
    pub contacts: Option<Vec<Value>>,
    pub messages: Option<Vec<WhatsAppMessageItem>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WhatsAppChange {
    pub value: WhatsAppValue,
    pub field: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WhatsAppEntry {
    pub id: String,
    pub changes: Vec<WhatsAppChange>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WhatsAppWebhookPayload {
    pub object: String,
    pub entry: Vec<WhatsAppEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct IntakeMetricsFilter {
    pub organization_id: Option<String>,
    pub source: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct IntakeErrorItem {
    pub error_id: String,
    pub source: String,
    pub error_type: String,
    pub message: String,
    pub timestamp: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct IntakeMetricsResponse {
    pub signals_received: u64,
    pub signals_rejected: u64,
    pub duplicate_signals: u64,
    pub ai_processing_failures: u64,
    pub unresolved_entities: u64,
    pub human_corrections: u64,
    pub incidents_created: u64,
    pub median_time_to_triage_seconds: f64,
    pub p95_time_to_triage_seconds: f64,
    pub current_intake_errors: Vec<IntakeErrorItem>,
    pub source_breakdown: std::collections::HashMap<String, u64>,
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
