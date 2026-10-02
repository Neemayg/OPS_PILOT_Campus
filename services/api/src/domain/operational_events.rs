use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationalEvent {
    pub id: String,
    pub event_type: String, // INCIDENT_CREATED, INCIDENT_TRIAGED, INCIDENT_ASSIGNED, TASK_ACCEPTED, TASK_STARTED, EVIDENCE_UPLOADED, DEVIATION_REPORTED, TASK_COMPLETED, VERIFICATION_REQUESTED, VERIFICATION_PASSED, VERIFICATION_FAILED, REWORK_REQUESTED, INCIDENT_CLOSED, INCIDENT_REOPENED
    pub actor_id: String,
    pub actor_name: String,
    pub actor_role: String,
    pub entity_type: String, // INCIDENT, WORK_PACKAGE, TASK, ASSET
    pub entity_id: String,
    pub summary: String,
    pub details: serde_json::Value,
    pub tenant_id: String,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquipmentIntegration {
    pub equipment_id: String,
    pub name: String,
    pub integration_state: String, // NOT_CONNECTED, CONNECTED, COMMAND_SUPPORTED, READ_ONLY, FAULTED
    pub is_physical_confirmation_required: bool,
    pub last_telemetry_timestamp: Option<String>,
}
