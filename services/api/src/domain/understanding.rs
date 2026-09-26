use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct IncidentUnderstandingRow {
    pub id: String,
    pub incident_id: String,
    pub model_provider: String,
    pub model_version: String,
    pub project_id: String,
    pub prompt_version: String,
    pub summary: String,
    pub language: String,
    pub category_candidate: Option<String>,
    pub issue_candidate: Option<String>,
    pub location_candidate: String, // JSON
    pub asset_candidate: String,    // JSON
    pub structured_payload: String, // JSON
    pub confidence: f64,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CandidateEntity {
    pub entity_type: String,
    pub raw_text: String,
    pub candidate_id: Option<String>,
    pub confidence: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GeminiStructuredPayload {
    pub summary: String,
    pub detected_language: String,
    pub category_candidate: Option<String>,
    pub issue_candidate: Option<String>,
    pub location_candidate: Option<CandidateEntity>,
    pub asset_candidate: Option<CandidateEntity>,
    pub urgency_cues: Vec<String>,
    pub environmental_cues: Vec<String>,
    pub extracted_facts: Vec<String>,
    pub missing_information: Vec<String>,
    pub understanding_confidence: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct IncidentUnderstandingResponse {
    pub id: String,
    pub incident_id: String,
    pub model_provider: String,
    pub model_version: String,
    pub project_id: String,
    pub prompt_version: String,
    pub summary: String,
    pub language: String,
    pub category_candidate: Option<String>,
    pub issue_candidate: Option<String>,
    pub location_candidate: Option<CandidateEntity>,
    pub asset_candidate: Option<CandidateEntity>,
    pub structured_payload: Value,
    pub confidence: f64,
    pub created_at: String,
}
