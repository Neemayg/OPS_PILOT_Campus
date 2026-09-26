use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum IncidentStatus {
    Reported,
    Triage,
    Assigned,
    InProgress,
    Resolved,
    Closed,
}

impl Default for IncidentStatus {
    fn default() -> Self {
        IncidentStatus::Reported
    }
}

impl ToString for IncidentStatus {
    fn to_string(&self) -> String {
        match self {
            IncidentStatus::Reported => "reported".to_string(),
            IncidentStatus::Triage => "triage".to_string(),
            IncidentStatus::Assigned => "assigned".to_string(),
            IncidentStatus::InProgress => "in_progress".to_string(),
            IncidentStatus::Resolved => "resolved".to_string(),
            IncidentStatus::Closed => "closed".to_string(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct Incident {
    pub id: String,
    pub raw_signal: String,
    pub reporter_id: Option<String>,
    pub location_id: Option<String>,
    pub asset_id: Option<String>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateIncidentRequest {
    pub raw_signal: String,
    pub reporter_id: Option<String>,
    pub location_id: Option<String>,
    pub asset_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct IncidentResponse {
    pub id: String,
    pub raw_signal: String,
    pub reporter_id: Option<String>,
    pub location_id: Option<String>,
    pub asset_id: Option<String>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}
