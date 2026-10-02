use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum VerificationStatus {
    Ready,
    InProgress,
    Passed,
    Failed,
    Partial,
    Blocked,
    RequiresRework,
}

impl ToString for VerificationStatus {
    fn to_string(&self) -> String {
        match self {
            VerificationStatus::Ready => "READY".to_string(),
            VerificationStatus::InProgress => "IN_PROGRESS".to_string(),
            VerificationStatus::Passed => "PASSED".to_string(),
            VerificationStatus::Failed => "FAILED".to_string(),
            VerificationStatus::Partial => "PARTIAL".to_string(),
            VerificationStatus::Blocked => "BLOCKED".to_string(),
            VerificationStatus::RequiresRework => "REQUIRES_REWORK".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum OutcomeStatus {
    Successful,
    SuccessfulWithFollowUp,
    PartiallyResolved,
    Failed,
    RequiresRework,
    Unverified,
}

impl ToString for OutcomeStatus {
    fn to_string(&self) -> String {
        match self {
            OutcomeStatus::Successful => "SUCCESSFUL".to_string(),
            OutcomeStatus::SuccessfulWithFollowUp => "SUCCESSFUL_WITH_FOLLOW_UP".to_string(),
            OutcomeStatus::PartiallyResolved => "PARTIALLY_RESOLVED".to_string(),
            OutcomeStatus::Failed => "FAILED".to_string(),
            OutcomeStatus::RequiresRework => "REQUIRES_REWORK".to_string(),
            OutcomeStatus::Unverified => "UNVERIFIED".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationCriterion {
    pub criterion_id: String,
    pub name: String,
    pub criterion_type: String, // SOP_STEPS_COMPLETE, EVIDENCE_CAPTURED, MEASUREMENT_PRESENT, NO_UNRESOLVED_DEVIATIONS, TELEMETRY_NORMALIZED, SUPERVISOR_APPROVAL
    pub is_mandatory: bool,
    pub is_satisfied: bool,
    pub failure_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationEvidence {
    pub id: String,
    pub evidence_type: String, // BEFORE_PHOTO, AFTER_PHOTO, MEASUREMENT, TECHNICIAN_NOTE, TELEMETRY_READING
    pub content_ref: String,
    pub ai_interpretation: Option<String>,
    pub integrity_hash: String,
    pub captured_by: String,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationRecord {
    pub id: String,
    pub tenant_id: String,
    pub incident_id: String,
    pub work_package_id: String,
    pub task_id: String,
    pub asset_id: String,
    pub verifier_id: String,
    pub verifier_role: String,
    pub status: String, // READY, IN_PROGRESS, PASSED, FAILED, BLOCKED, REQUIRES_REWORK
    pub criteria: Vec<VerificationCriterion>,
    pub evidence: Vec<VerificationEvidence>,
    pub decision_rationale: String,
    pub block_reasons: Vec<String>,
    pub timestamp: String,
    pub provenance: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationalOutcome {
    pub id: String,
    pub tenant_id: String,
    pub incident_id: String,
    pub asset_id: String,
    pub intervention_performed: String,
    pub expected_outcome: String,
    pub actual_outcome: String,
    pub outcome_status: String, // SUCCESSFUL, SUCCESSFUL_WITH_FOLLOW_UP, PARTIALLY_RESOLVED, FAILED, REQUIRES_REWORK, UNVERIFIED
    pub verification_result: String,
    pub downtime_hours: f64,
    pub labor_effort_hours: f64,
    pub sla_result: String, // SLA_MET, SLA_BREACHED
    pub recurrence_status: String, // NONE, RECURRENCE_DETECTED
    pub asset_state_before: String,
    pub asset_state_after: String,
    pub follow_up_required: bool,
    pub preventive_recommendation_generated: Option<String>,
    pub evidence_refs: Vec<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClosureDecision {
    pub id: String,
    pub tenant_id: String,
    pub incident_id: String,
    pub decision_type: String, // PROPOSE_CLOSURE, APPROVE_CLOSURE, REJECT_CLOSURE, REQUEST_REWORK, REOPEN
    pub decision_maker_id: String,
    pub decision_maker_role: String,
    pub rationale: String,
    pub policy_compliance_status: String,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecurrenceLink {
    pub id: String,
    pub previous_incident_id: String,
    pub new_incident_id: String,
    pub asset_id: String,
    pub time_delta_hours: f64,
    pub similarity_score: f64,
    pub evidence_summary: String,
    pub detected_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhatIfClosureOption {
    pub option_name: String, // CLOSE_NOW, REQUIRE_REWORK, KEEP_DEGRADED_MONITOR, DISPATCH_INSPECTION
    pub projected_sla_impact: String,
    pub projected_recurrence_risk: String,
    pub projected_asset_risk: String,
    pub estimated_workload_hours: f64,
    pub required_approvals: Vec<String>,
    pub operational_disruption: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhatIfClosureSimulationResult {
    pub incident_id: String,
    pub asset_id: String,
    pub current_verification_status: String,
    pub simulation_options: Vec<WhatIfClosureOption>,
    pub recommended_action: String,
    pub rationale: String,
    pub important_notice: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutcomeOverviewResponse {
    pub awaiting_verification_count: i64,
    pub verification_failed_count: i64,
    pub rework_required_count: i64,
    pub closure_pending_count: i64,
    pub recently_verified_outcomes: Vec<OperationalOutcome>,
    pub recurrence_alerts: Vec<RecurrenceLink>,
    pub verification_metrics: serde_json::Value,
}
