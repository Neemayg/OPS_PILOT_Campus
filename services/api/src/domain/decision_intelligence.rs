use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// Decision Context — structured composite view of all factors
// ---------------------------------------------------------------------------

/// The full operational context assembled before making a decision recommendation.
/// Every field is sourced from authoritative Rust state — never invented.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionContext {
    pub context_id: String,
    pub incident_id: String,
    pub incident_raw_signal: String,

    // Priority signals
    pub incident_priority: String,  // P1..P4
    pub sla_remaining_minutes: Option<i64>,
    pub sla_risk_level: String,     // "HIGH", "MEDIUM", "LOW", "NONE"

    // Location & asset
    pub location_id: Option<String>,
    pub asset_id: Option<String>,
    pub asset_recurrence_count: usize,
    pub asset_risk_level: String,

    // Assignment context
    pub assigned_technician_id: Option<String>,
    pub assigned_technician_name: Option<String>,
    pub assigned_technician_active_tasks: usize,

    // Workload snapshot
    pub team_workload_snapshot: WorkloadSnapshot,

    // Dependencies
    pub dependency_alerts: Vec<DependencyAlert>,

    // Historical context
    pub historical_resolution_minutes: Option<f64>,
    pub recurrence_pattern_id: Option<String>,

    // Policy constraints
    pub approval_required: bool,
    pub policy_rule_ids: Vec<String>,

    pub assembled_at: String,
}

// ---------------------------------------------------------------------------
// Workload Snapshot — team capacity at the moment of decision
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkloadSnapshot {
    pub snapshot_id: String,
    pub snapshot_at: String,
    pub total_active_tasks: usize,
    pub total_pending_approvals: usize,
    pub total_overdue_tasks: usize,
    pub technician_loads: Vec<TechnicianLoad>,
    pub sla_risk_concentration: String, // "HIGH", "MEDIUM", "LOW"
    pub overloaded_technicians: Vec<String>,
    pub available_technicians: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechnicianLoad {
    pub technician_id: String,
    pub name: String,
    pub team: String,
    pub role: String,
    pub active_tasks: usize,
    pub overdue_tasks: usize,
    pub sla_at_risk_tasks: usize,
    pub estimated_capacity: String, // "AVAILABLE", "MODERATE", "OVERLOADED"
    pub skills: Vec<String>,
    pub location_scope: String,
}

// ---------------------------------------------------------------------------
// Dependency Alert — operational blockers detected before dispatch
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyAlert {
    pub alert_id: String,
    pub blocker_type: String, // "APPROVAL_PENDING", "SKILL_UNAVAILABLE", "PART_UNAVAILABLE", "RELATED_INCIDENT_OPEN", "TECHNICIAN_OCCUPIED"
    pub description: String,
    pub blocking_entity_id: Option<String>,
    pub blocking_entity_type: Option<String>,
    pub severity: String,  // "BLOCKING", "DEGRADED", "INFORMATIONAL"
    pub detected_at: String,
}

// ---------------------------------------------------------------------------
// Routing Recommendation — explainable assignment proposal
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingRecommendation {
    pub recommendation_id: String,
    pub incident_id: String,
    pub recommended_assignee_id: Option<String>,
    pub recommended_assignee_name: Option<String>,
    pub recommended_team: Option<String>,
    pub confidence: f64,
    pub explanation: DecisionExplanation,
    pub alternatives: Vec<RoutingAlternative>,
    pub policy_constraint: String,
    pub requires_approval: bool,
    pub status: String, // "PROPOSED", "ACCEPTED", "REJECTED", "MODIFIED"
    pub accepted_by: Option<String>,
    pub human_decision: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingAlternative {
    pub assignee_id: Option<String>,
    pub assignee_name: Option<String>,
    pub team: Option<String>,
    pub rationale: String,
    pub trade_off: String,
}

// ---------------------------------------------------------------------------
// Decision Explanation — WHAT / WHY / EVIDENCE / CONSTRAINTS / ALTERNATIVES
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionExplanation {
    pub what: String,
    pub why: Vec<String>,
    pub evidence: Vec<String>,
    pub constraints: Vec<String>,
    pub alternatives_summary: String,
    pub policy: String,
    pub confidence: f64,
    pub expected_effect: String,
}

// ---------------------------------------------------------------------------
// Priority Recommendation — explainable priority signal
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriorityRecommendation {
    pub recommendation_id: String,
    pub incident_id: String,
    pub recommended_priority: String, // "P1", "P2", "P3", "P4"
    pub current_priority: Option<String>,
    pub confidence: f64,
    pub explanation: DecisionExplanation,
    pub status: String,
    pub created_at: String,
}

// ---------------------------------------------------------------------------
// SLA-Aware Dispatch Recommendation
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlaDispatchRecommendation {
    pub recommendation_id: String,
    pub incident_id: String,
    pub sla_remaining_minutes: i64,
    pub sla_target_minutes: i64,
    pub risk_level: String,
    pub recommended_action: String, // "REASSIGN", "ESCALATE", "SUPERVISOR_REVIEW", "EXPEDITE", "ACKNOWLEDGE"
    pub recommended_assignee_id: Option<String>,
    pub reasoning: String,
    pub evidence: Vec<String>,
    pub policy_constraint: String,
    pub requires_approval: bool,
    pub status: String,
    pub created_at: String,
}

// ---------------------------------------------------------------------------
// What-If Analysis — read-only scenario mode, never mutates state
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhatIfQuery {
    pub scenario_id: String,
    pub incident_id: String,
    pub scenario_type: String, // "REASSIGN_TO_TEAM", "DELAY_SLA_TASK", "PARALLEL_DISPATCH", "SKIP_APPROVAL"
    pub hypothetical_assignee_id: Option<String>,
    pub hypothetical_team: Option<String>,
    pub delay_minutes: Option<i64>,
    pub requested_by: String,
    pub requested_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhatIfAnalysis {
    pub scenario_id: String,
    pub incident_id: String,
    pub scenario_type: String,
    pub scenario_description: String,
    pub projected_consequences: Vec<String>,
    pub projected_sla_risk: String,
    pub projected_workload_impact: String,
    pub policy_permissibility: String, // "PERMITTED", "REQUIRES_APPROVAL", "BLOCKED_BY_POLICY"
    pub blocking_constraints: Vec<String>,
    pub confidence: f64,
    pub important_notice: String, // Always: "THIS IS AN ANALYSIS ONLY. NO STATE WAS MODIFIED."
    pub analyzed_at: String,
}

// ---------------------------------------------------------------------------
// Decision Feedback — historical evidence from institutional memory
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionFeedback {
    pub feedback_id: String,
    pub incident_id: String,
    pub recommendation_id: String,
    pub recommendation_type: String, // "ROUTING", "PRIORITY", "SLA_DISPATCH"
    pub recommended_action: String,
    pub human_decision: String,   // "ACCEPTED", "MODIFIED", "REJECTED"
    pub human_modified_to: Option<String>,
    pub outcome: Option<String>,  // "SUCCESSFUL", "PARTIAL", "FAILED"
    pub resolution_minutes: Option<f64>,
    pub sla_met: Option<bool>,
    pub recorded_by: String,
    pub created_at: String,
}

// ---------------------------------------------------------------------------
// Decision Intelligence Overview — Command Center Section 7
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionIntelligenceOverview {
    pub decisions_requiring_attention: Vec<DecisionAttentionItem>,
    pub routing_recommendations: Vec<RoutingRecommendation>,
    pub sla_dispatch_recommendations: Vec<SlaDispatchRecommendation>,
    pub workload_snapshot: WorkloadSnapshot,
    pub dependency_alerts: Vec<DependencyAlert>,
    pub evaluation: DecisionQualityMetrics,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionAttentionItem {
    pub item_id: String,
    pub incident_id: String,
    pub category: String,       // "SLA_RISK", "OVERLOADED_TEAM", "BLOCKED_TASK", "ASSIGNMENT_CONFLICT", "ESCALATION_CANDIDATE"
    pub severity: String,       // "CRITICAL", "HIGH", "MEDIUM"
    pub description: String,
    pub recommended_action: String,
    pub policy_constraint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionQualityMetrics {
    pub routing_recommendation_acceptance_rate: f64,
    pub human_modification_rate: f64,
    pub recommendation_rejection_rate: f64,
    pub sla_outcome_success_rate: f64,
    pub duplicate_dispatch_prevention_count: usize,
    pub average_decision_latency_ms: f64,
    pub baseline_note: String,
    pub verification_status: String,
}
