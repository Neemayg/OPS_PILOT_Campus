use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct IncidentDecisionRow {
    pub id: String,
    pub incident_id: String,
    pub context_id: String,
    pub model_provider: String,
    pub model_version: String,
    pub preset_version: String,
    pub recommended_priority: String,
    pub recommended_routing: String,
    pub requires_approval: i64, // 1 or 0 for boolean in SQLite
    pub escalation_level: String,
    pub confidence: f64,
    pub reasoning: String,
    pub structured_payload: String, // JSON
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RecommendationPayload {
    pub decision_id: String,
    pub recommended_priority: String,
    pub recommended_routing: String,
    pub requires_approval: bool,
    pub escalation_level: String,
    pub confidence: f64,
    pub reasoning: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OperationalDecisionResponse {
    pub id: String,
    pub incident_id: String,
    pub context_id: String,
    pub model_provider: String,
    pub model_version: String,
    pub preset_version: String,
    pub recommendation: RecommendationPayload,
    pub created_at: String,
}
