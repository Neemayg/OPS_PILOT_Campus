use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum PlanningStrategy {
    RiskFirst,
    SlaFirst,
    MinimumDisruption,
    WorkloadBalanced,
    BatchByLocation,
}

impl ToString for PlanningStrategy {
    fn to_string(&self) -> String {
        match self {
            PlanningStrategy::RiskFirst => "RISK_FIRST".to_string(),
            PlanningStrategy::SlaFirst => "SLA_FIRST".to_string(),
            PlanningStrategy::MinimumDisruption => "MINIMUM_DISRUPTION".to_string(),
            PlanningStrategy::WorkloadBalanced => "WORKLOAD_BALANCED".to_string(),
            PlanningStrategy::BatchByLocation => "BATCH_BY_LOCATION".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaintenanceWindowConstraint {
    pub location_id: String,
    pub preferred_window: String,  // e.g., "Saturday 08:00-12:00"
    pub restricted_window: String, // e.g., "Weekdays 09:00-16:00"
    pub restriction_reason: String, // e.g., "High tenant occupancy / business hours"
    pub max_concurrent_disruptions: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaintenanceQueueItem {
    pub id: String,
    pub asset_id: String,
    pub asset_name: String,
    pub location_id: String,
    pub subsystem: String,
    pub risk_state: String, // STABLE, ELEVATED, HIGH, CRITICAL
    pub priority_score: f64,
    pub recommended_action: String,
    pub required_team: String,
    pub required_skill: String,
    pub estimated_effort_hours: f64,
    pub overdue_days: i64,
    pub contributing_evidence: Vec<String>,
    pub status: String, // QUEUED, SCHEDULED, IN_PROGRESS, COMPLETED
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocationBatchOpportunity {
    pub location_id: String,
    pub location_name: String,
    pub asset_ids: Vec<String>,
    pub combined_actions: Vec<String>,
    pub required_team: String,
    pub separate_visit_hours: f64,
    pub batched_visit_hours: f64,
    pub hours_saved: f64,
    pub operational_disruption_impact: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaintenancePlan {
    pub id: String,
    pub tenant_id: String,
    pub name: String,
    pub planning_window: String, // e.g., "Next 7 Days"
    pub strategy: String,        // RISK_FIRST, BATCH_BY_LOCATION, etc.
    pub candidate_assets_count: i64,
    pub queue_items: Vec<MaintenanceQueueItem>,
    pub location_batches: Vec<LocationBatchOpportunity>,
    pub total_estimated_effort_hours: f64,
    pub maintenance_window: MaintenanceWindowConstraint,
    pub operational_disruption_level: String, // MINIMAL, MODERATE, HIGH
    pub approval_status: String,              // PROPOSED, APPROVED, MODIFIED, REJECTED
    pub policy_compliance_status: String,
    pub provenance_rationale: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanWhatIfComparisonOption {
    pub strategy_name: String, // RISK_FIRST, BATCH_BY_LOCATION, MINIMUM_DISRUPTION
    pub plan_name: String,
    pub total_tasks: usize,
    pub assets_covered_count: usize,
    pub total_labor_hours: f64,
    pub workload_concentration_index: f64,
    pub sla_breach_risk: String,
    pub operational_disruption: String,
    pub required_approvals: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanWhatIfSimulationResult {
    pub tenant_id: String,
    pub comparison_options: Vec<PlanWhatIfComparisonOption>,
    pub recommended_strategy: String,
    pub rationale: String,
    pub important_notice: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FleetPortfolioView {
    pub total_assets: i64,
    pub healthy_count: i64,
    pub monitored_count: i64,
    pub degraded_count: i64,
    pub at_risk_count: i64,
    pub critical_count: i64,

    pub coverage_due_count: i64,
    pub coverage_scheduled_count: i64,
    pub coverage_completed_count: i64,
    pub coverage_overdue_count: i64,

    pub risk_distribution_by_building: serde_json::Value,
    pub risk_distribution_by_subsystem: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreventivePlanningOverviewResponse {
    pub high_risk_assets_count: i64,
    pub queued_preventive_items: Vec<MaintenanceQueueItem>,
    pub location_batches: Vec<LocationBatchOpportunity>,
    pub active_plans: Vec<MaintenancePlan>,
    pub fleet_portfolio: FleetPortfolioView,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewPlanRequest {
    pub plan_id: String,
    pub decision: String, // APPROVE, MODIFY, REJECT
    pub reviewer_id: String,
    pub review_notes: Option<String>,
}
