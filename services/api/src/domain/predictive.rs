use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecurrencePattern {
    pub pattern_id: String,
    pub pattern_type: String, // "same_asset", "same_location", "same_subsystem", "same_incident_type", "repeat_sla_breach"
    pub entity_id: String,
    pub entity_name: String,
    pub recurrence_count: usize,
    pub observation_window_days: u32,
    pub supporting_incidents: Vec<String>,
    pub confidence: f64,
    pub last_occurred_at: String,
    pub category_tag: String, // "DETERMINISTIC PATTERN"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetRiskSignal {
    pub asset_id: String,
    pub asset_name: String,
    pub location_id: Option<String>,
    pub risk_level: String, // "CRITICAL", "ELEVATED", "NORMAL"
    pub risk_score: f64,    // 0.0 to 100.0
    pub reasons: Vec<String>,
    pub incident_count_90d: usize,
    pub unresolved_count: usize,
    pub repeat_repair_count: usize,
    pub sla_impact_count: usize,
    pub last_incident_at: Option<String>,
    pub category_tag: String, // "DETERMINISTIC PATTERN"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationalHotspot {
    pub location_id: String,
    pub location_name: String,
    pub incident_count: usize,
    pub incident_types: Vec<String>,
    pub time_window_days: u32,
    pub recurrence_trend: String, // "INCREASING", "STABLE", "DECREASING"
    pub affected_assets: Vec<String>,
    pub category_tag: String, // "DETERMINISTIC PATTERN"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlaRiskAlert {
    pub incident_id: String,
    pub task_id: Option<String>,
    pub title: String,
    pub elapsed_minutes: i64,
    pub sla_target_minutes: i64,
    pub risk_score: f64, // 0.0 to 1.0
    pub risk_level: String, // "HIGH", "MEDIUM", "LOW"
    pub reasons: Vec<String>,
    pub assigned_technician_id: Option<String>,
    pub current_state: String,
    pub category_tag: String, // "DETERMINISTIC PATTERN"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechnicianWorkload {
    pub technician_id: String,
    pub name: String,
    pub role: String,
    pub active_tasks: usize,
    pub completed_tasks: usize,
    pub overdue_tasks: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkloadContext {
    pub active_technicians_count: usize,
    pub assigned_tasks_count: usize,
    pub pending_approvals_count: usize,
    pub overdue_tasks_count: usize,
    pub technician_workloads: Vec<TechnicianWorkload>,
    pub team_distribution_summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProactiveRecommendation {
    pub recommendation_id: String,
    pub title: String,
    pub reason: String,
    pub supporting_evidence: Vec<String>,
    pub affected_entity_id: String,
    pub affected_entity_type: String, // "ASSET", "LOCATION", "WORKFLOW"
    pub confidence: f64,
    pub model_version: String,
    pub policy_implication: String,
    pub status: String, // "PROPOSED", "ACCEPTED", "DISMISSED"
    pub category_tag: String, // "MODEL RECOMMENDATION" or "AI-ASSISTED INTERPRETATION"
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PredictiveEvaluation {
    pub recurrence_detection_precision: f64,
    pub hotspot_detection_usefulness: f64,
    pub sla_risk_accuracy: f64,
    pub recommendation_acceptance_rate: f64,
    pub false_positive_rate: f64,
    pub human_correction_rate: f64,
    pub verification_status: String, // "OBSERVED_EVALUATED" or "NOT YET VERIFIED"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveOperationsOverview {
    pub open_incidents_count: usize,
    pub critical_incidents_count: usize,
    pub sla_at_risk_count: usize,
    pub active_technicians_count: usize,
    pub pending_approvals_count: usize,
    pub sla_risk_alerts: Vec<SlaRiskAlert>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationalRisksOverview {
    pub recurring_assets: Vec<AssetRiskSignal>,
    pub hotspot_locations: Vec<OperationalHotspot>,
    pub recurrence_patterns: Vec<RecurrencePattern>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProactiveIntelligenceOverview {
    pub recommendations: Vec<ProactiveRecommendation>,
    pub workload_context: WorkloadContext,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandCenterOverviewResponse {
    pub live_operations: LiveOperationsOverview,
    pub operational_risks: OperationalRisksOverview,
    pub proactive_intelligence: ProactiveIntelligenceOverview,
    pub evaluation_summary: PredictiveEvaluation,
}
