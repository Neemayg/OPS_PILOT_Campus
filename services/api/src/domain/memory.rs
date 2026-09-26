use crate::domain::incident::Incident;
use crate::domain::outcome::OutcomeResponse;
use crate::domain::task::TaskResponse;
use crate::domain::verification::VerificationResponse;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetHistoryResponse {
    pub asset_id: String,
    pub incidents: Vec<Incident>,
    pub tasks: Vec<TaskResponse>,
    pub verifications: Vec<VerificationResponse>,
    pub outcomes: Vec<OutcomeResponse>,
    pub total_incidents: usize,
    pub total_reworks: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocationHistoryResponse {
    pub location_id: String,
    pub incidents: Vec<Incident>,
    pub tasks: Vec<TaskResponse>,
    pub verifications: Vec<VerificationResponse>,
    pub outcomes: Vec<OutcomeResponse>,
    pub total_incidents: usize,
    pub total_reworks: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecurrenceInfo {
    pub incident_id: String,
    pub is_repeat: bool,
    pub repeat_count: usize,
    pub prior_incident_ids: Vec<String>,
    pub recurrence_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplayEvent {
    pub id: String,
    pub timestamp: String,
    pub event_type: String,
    pub actor_id: String,
    pub resource_type: String,
    pub resource_id: String,
    pub details: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DurationSummary {
    pub total_resolution_duration_seconds: Option<i64>,
    pub time_to_task_creation_seconds: Option<i64>,
    pub time_to_task_completion_seconds: Option<i64>,
    pub time_to_verification_seconds: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceabilityGraph {
    pub incident_id: String,
    pub understanding_id: Option<String>,
    pub context_id: Option<String>,
    pub decision_id: Option<String>,
    pub policy_evaluation_id: Option<String>,
    pub task_ids: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub verification_ids: Vec<String>,
    pub outcome_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncidentReplayResponse {
    pub incident_id: String,
    pub timeline_version: String,
    pub current_state: String,
    pub events: Vec<ReplayEvent>,
    pub duration_summary: DurationSummary,
    pub traceability: TraceabilityGraph,
}
