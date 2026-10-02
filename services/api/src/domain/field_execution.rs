use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SopStep {
    pub step_number: usize,
    pub title: String,
    pub description: String,
    pub is_mandatory: bool,
    pub is_completed: bool,
    pub completed_at: Option<String>,
    pub completed_by: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskContextPack {
    pub task_id: String,
    pub work_package_id: String,
    pub asset_id: String,
    pub asset_name: String,
    pub location_id: String,
    pub location_name: String,
    pub incident_summary: String,
    pub current_asset_status: String,
    pub recent_telemetry_summary: String,
    pub historical_incident_count: i64,
    pub sop_id: String,
    pub sop_title: String,
    pub sop_steps: Vec<SopStep>,
    pub safety_requirements: Vec<String>,
    pub required_evidence_types: Vec<String>,
    pub policy_constraints: Vec<String>,
    pub estimated_duration_hours: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldEvidenceItem {
    #[serde(default)]
    pub id: String,
    pub task_id: String,
    pub asset_id: String,
    pub evidence_type: String, // BEFORE_PHOTO, DURING_PHOTO, AFTER_PHOTO, TECHNICIAN_NOTE, VOICE_NOTE, MEASUREMENT
    pub content_or_path: String,
    pub technician_notes: Option<String>,
    pub ai_interpretation: Option<String>,
    #[serde(default)]
    pub integrity_hash: String,
    pub captured_by: String,
    #[serde(default)]
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldExecutionDeviation {
    #[serde(default)]
    pub id: String,
    pub task_id: String,
    pub asset_id: String,
    pub deviation_type: String, // UNEXPECTED_DAMAGE, MISSING_PART, UNSAFE_CONDITION, WRONG_ASSET, SUBSYSTEM_BLOCKAGE
    pub description: String,
    pub recommended_plan_modification: String,
    #[serde(default)]
    pub status: String, // REPORTED, APPROVED_BY_SUPERVISOR, REJECTED_BY_SUPERVISOR
    pub reported_by: String,
    #[serde(default)]
    pub created_at: String,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CopilotQueryRequest {
    pub task_id: String,
    pub question: String,
    pub language: Option<String>, // EN, HI, HINGLISH
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CopilotQueryResponse {
    pub task_id: String,
    pub answer: String,
    pub grounded_sop_step: Option<usize>,
    pub language: String,
    pub confidence_score: f64,
    pub disclaimer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskVerificationReadiness {
    pub task_id: String,
    pub is_ready_for_verification: bool,
    pub completed_steps_count: usize,
    pub total_steps_count: usize,
    pub submitted_evidence_count: usize,
    pub missing_evidence_types: Vec<String>,
    pub active_deviations_count: usize,
    pub summary_status: String, // READY_FOR_VERIFICATION, INCOMPLETE_EVIDENCE, DEVIATION_PENDING
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewDeviationRequest {
    pub deviation_id: String,
    pub decision: String, // APPROVE, REJECT
    pub supervisor_id: String,
    pub review_notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldExecutionOverviewResponse {
    pub active_assigned_tasks_count: i64,
    pub offline_sync_pending_count: i64,
    pub active_deviations: Vec<FieldExecutionDeviation>,
    pub recent_evidence: Vec<FieldEvidenceItem>,
    pub current_task_context: Option<TaskContextPack>,
}
