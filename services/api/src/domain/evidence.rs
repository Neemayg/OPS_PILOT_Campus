use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EvidenceType {
    Photo,
    Note,
    Checklist,
    Document,
}

impl EvidenceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            EvidenceType::Photo => "PHOTO",
            EvidenceType::Note => "NOTE",
            EvidenceType::Checklist => "CHECKLIST",
            EvidenceType::Document => "DOCUMENT",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "PHOTO" | "IMAGE" => EvidenceType::Photo,
            "NOTE" | "TEXT" => EvidenceType::Note,
            "CHECKLIST" => EvidenceType::Checklist,
            "DOCUMENT" | "PDF" => EvidenceType::Document,
            _ => EvidenceType::Note,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct EvidenceRow {
    pub id: String,
    pub task_id: String,
    pub incident_id: String,
    pub submitted_by: String,
    pub evidence_type: String,
    pub storage_reference: String,
    pub mime_type: String,
    pub file_size: i64,
    pub checksum: String,
    pub submitted_at: String,
    pub metadata: String,
    pub status: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct EvidenceAnalysisRow {
    pub id: String,
    pub evidence_id: String,
    pub task_id: String,
    pub model_provider: String,
    pub model_version: String,
    pub observations: String,
    pub completion_cues: String,
    pub risk_cues: String,
    pub contradictions: String,
    pub confidence: f64,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChecklistItem {
    pub id: String,
    pub label: String,
    pub required: bool,
    pub completed: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChecklistSubmission {
    pub checklist_id: String,
    pub items: Vec<ChecklistItem>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NoteSubmission {
    pub text: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EvidenceAnalysisResponse {
    pub id: String,
    pub evidence_id: String,
    pub task_id: String,
    pub model_provider: String,
    pub model_version: String,
    pub observations: Vec<String>,
    pub completion_cues: Vec<String>,
    pub risk_cues: Vec<String>,
    pub contradictions: Vec<String>,
    pub confidence: f64,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EvidenceResponse {
    pub id: String,
    pub task_id: String,
    pub incident_id: String,
    pub submitted_by: String,
    pub evidence_type: String,
    pub storage_reference: String,
    pub mime_type: String,
    pub file_size: i64,
    pub checksum: String,
    pub submitted_at: String,
    pub metadata: serde_json::Value,
    pub status: String,
    pub analysis: Option<EvidenceAnalysisResponse>,
}
