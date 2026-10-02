use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ResolutionStrategy {
    FastestSafeResolution,
    MinimumDisruption,
    SlaFirst,
    PreventiveResolution,
}

impl ToString for ResolutionStrategy {
    fn to_string(&self) -> String {
        match self {
            ResolutionStrategy::FastestSafeResolution => "FASTEST_SAFE_RESOLUTION".to_string(),
            ResolutionStrategy::MinimumDisruption => "MINIMUM_DISRUPTION".to_string(),
            ResolutionStrategy::SlaFirst => "SLA_FIRST".to_string(),
            ResolutionStrategy::PreventiveResolution => "PREVENTIVE_RESOLUTION".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskDependency {
    pub task_id: String,
    pub depends_on_task_id: String,
    pub dependency_type: String, // HARD_PREREQUISITE, SOFT_PREREQUISITE
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceRequirement {
    pub required_team: String,
    pub required_skill: String,
    pub optional_skill: Option<String>,
    pub estimated_effort_minutes: i64,
    pub required_evidence_types: Vec<String>, // PHOTO, SIGNATURE, TEST_METRIC
    pub required_tools_or_parts: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlannedTask {
    pub id: String,
    pub title: String,
    pub description: String,
    pub assigned_team: String,
    pub assigned_user_id: Option<String>,
    pub sequence_order: i64,
    pub resource_req: ResourceRequirement,
    pub dependencies: Vec<String>, // list of prerequisite task_ids
    pub is_blocked: bool,
    pub status: String, // PLANNED, DISPATCHED, IN_PROGRESS, VERIFYING, COMPLETED
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolutionPlan {
    pub id: String,
    pub incident_id: String,
    pub cluster_id: Option<String>,
    pub objective: String,
    pub strategy: String, // FASTEST_SAFE_RESOLUTION, MINIMUM_DISRUPTION, SLA_FIRST, PREVENTIVE_RESOLUTION
    pub strategy_rationale: String,
    pub proposed_tasks: Vec<PlannedTask>,
    pub dependencies: Vec<TaskDependency>,
    pub required_teams: Vec<String>,
    pub priority: String,
    pub requires_supervisor_approval: bool,
    pub verification_procedure: String,
    pub expected_outcome: String,
    pub status: String, // PROPOSED, APPROVED, MODIFIED, REJECTED
    pub governance_status: String, // PERMITTED, REQUIRES_APPROVAL, BLOCKED
    pub tenant_id: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkPackage {
    pub id: String,
    pub resolution_plan_id: String,
    pub incident_id: String,
    pub title: String,
    pub description: String,
    pub total_tasks: i64,
    pub completed_tasks: i64,
    pub blocked_tasks: i64,
    pub participating_teams: Vec<String>,
    pub status: String, // PLANNED, IN_PROGRESS, VERIFYING, COMPLETED
    pub tenant_id: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewPlanRequest {
    pub plan_id: String,
    pub action: String, // APPROVE_PLAN, MODIFY_PLAN, REJECT_PLAN, REQUEST_REVIEW
    pub modified_tasks: Option<Vec<PlannedTask>>,
    pub reviewed_by: String,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparePlanOption {
    pub plan_name: String,
    pub scope_description: String,
    pub total_tasks: i64,
    pub participating_teams: Vec<String>,
    pub estimated_duration_minutes: i64,
    pub projected_sla_remaining_mins: i64,
    pub operational_interruption_level: String, // LOW, MEDIUM, HIGH
    pub required_approvals: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhatIfPlanComparisonResult {
    pub incident_id: String,
    pub baseline_hypothesis: String,
    pub options: Vec<ComparePlanOption>,
    pub recommended_plan_index: usize,
    pub recommendation_rationale: String,
    pub important_notice: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrchestrationOverviewResponse {
    pub active_work_packages: Vec<WorkPackage>,
    pub pending_plan_approvals: Vec<ResolutionPlan>,
    pub total_active_tasks: i64,
    pub blocked_tasks_count: i64,
}
