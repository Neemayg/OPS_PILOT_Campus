use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct IncidentContextRow {
    pub id: String,
    pub incident_id: String,
    pub context_version: String,
    pub knowledge_version: String,
    pub resolved_entities: String,  // JSON
    pub relationships: String,      // JSON
    pub relevant_facts: String,     // JSON
    pub procedures: String,         // JSON
    pub policies: String,           // JSON
    pub people: String,             // JSON
    pub assets: String,             // JSON
    pub history: String,            // JSON
    pub evidence: String,           // JSON
    pub uncertainties: String,      // JSON
    pub structured_payload: String, // JSON
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OperationalContextResponse {
    pub id: String,
    pub incident_id: String,
    pub context_version: String,
    pub knowledge_version: String,
    pub resolved_entities: Value,
    pub relationships: Value,
    pub relevant_facts: Value,
    pub procedures: Value,
    pub policies: Value,
    pub people: Value,
    pub assets: Value,
    pub history: Value,
    pub evidence: Value,
    pub uncertainties: Value,
    pub structured_payload: Value,
    pub created_at: String,
}
