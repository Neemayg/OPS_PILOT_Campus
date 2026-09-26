use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub backend: Option<String>,
    pub version: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct IncidentResponse {
    pub id: String,
    pub raw_signal: String,
    pub reporter_id: Option<String>,
    pub location_id: Option<String>,
    pub asset_id: Option<String>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CreateIncidentRequest {
    pub raw_signal: String,
    pub reporter_id: Option<String>,
    pub location_id: Option<String>,
    pub asset_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UnderstandingResponse {
    pub id: String,
    pub incident_id: String,
    pub model_provider: String,
    pub model_version: String,
    pub project_id: String,
    pub prompt_version: String,
    pub summary: String,
    pub language: String,
    pub category_candidate: Option<String>,
    pub issue_candidate: Option<String>,
    pub location_candidate: Option<Value>,
    pub asset_candidate: Option<Value>,
    pub structured_payload: Value,
    pub confidence: f64,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ContextResponse {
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

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DecisionResponse {
    pub id: String,
    pub incident_id: String,
    pub context_id: String,
    pub model_provider: String,
    pub model_version: String,
    pub preset_version: String,
    pub recommendation: RecommendationPayload,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RuleTraceItem {
    pub rule_id: String,
    pub description: String,
    pub condition: String,
    pub observed: String,
    pub matched: bool,
    pub effect: String,
    pub required_authority: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PolicyEvaluationResponse {
    pub id: String,
    pub incident_id: String,
    pub decision_id: String,
    pub context_id: String,
    pub policy_version: String,
    pub result: String,
    pub permitted_actions: Vec<String>,
    pub blocked_actions: Vec<String>,
    pub required_authority: String,
    pub matched_rules: Vec<String>,
    pub rule_trace: Vec<RuleTraceItem>,
    pub conflict_details: Option<Value>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TaskApprovalResponse {
    pub id: String,
    pub task_id: String,
    pub incident_id: String,
    pub approver_id: String,
    pub approver_role: String,
    pub approval_status: String,
    pub comments: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TaskNotificationResponse {
    pub id: String,
    pub task_id: String,
    pub recipient_id: String,
    pub channel: String,
    pub message: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TaskResponse {
    pub id: String,
    pub incident_id: String,
    pub policy_evaluation_id: String,
    pub decision_id: String,
    pub context_id: String,
    pub title: String,
    pub description: String,
    pub assigned_to: Option<String>,
    pub assigned_by: Option<String>,
    pub required_role: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub approvals: Vec<TaskApprovalResponse>,
    pub notifications: Vec<TaskNotificationResponse>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EvidenceAnalysisResponse {
    pub id: String,
    pub evidence_id: String,
    pub task_id: String,
    pub model_provider: String,
    pub model_version: String,
    pub observations: Vec<String>,
    pub completion_cues: Vec<String>,
    pub risk_cues: Vec<String>,
    pub contradictions: Vec<String>,
    pub confidence: f64,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EvidenceResponse {
    pub id: String,
    pub task_id: String,
    pub incident_id: String,
    pub submitted_by: String,
    pub evidence_type: String,
    pub storage_reference: String,
    pub mime_type: String,
    pub file_size: u64,
    pub checksum: String,
    pub submitted_at: String,
    pub metadata: Value,
    pub status: String,
    pub analysis: Option<EvidenceAnalysisResponse>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VerificationRuleTraceItem {
    pub rule_id: String,
    pub description: String,
    pub matched: bool,
    pub effect: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VerificationResponse {
    pub id: String,
    pub task_id: String,
    pub incident_id: String,
    pub verifier_id: String,
    pub verifier_role: String,
    pub result: String,
    pub verification_rule_version: String,
    pub rule_trace: Vec<VerificationRuleTraceItem>,
    pub evidence_ids: Vec<String>,
    pub checklist_status: Value,
    pub comments: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct OutcomeResponse {
    pub id: String,
    pub incident_id: String,
    pub task_id: String,
    pub verification_id: String,
    pub result: String,
    pub resolution_type: String,
    pub resolved_at: String,
    pub resolution_duration_seconds: Option<i64>,
    pub rework_count: i64,
    pub verification_status: String,
    pub actor_id: String,
    pub actor_role: String,
    pub asset_id: Option<String>,
    pub location_id: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ReplayEvent {
    pub id: String,
    pub timestamp: String,
    pub event_type: String,
    pub actor_id: String,
    pub resource_type: String,
    pub resource_id: String,
    pub details: Value,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DurationSummary {
    pub total_resolution_duration_seconds: Option<i64>,
    pub time_to_task_creation_seconds: Option<i64>,
    pub time_to_task_completion_seconds: Option<i64>,
    pub time_to_verification_seconds: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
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

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct IncidentReplayResponse {
    pub incident_id: String,
    pub timeline_version: String,
    pub current_state: String,
    pub events: Vec<ReplayEvent>,
    pub duration_summary: DurationSummary,
    pub traceability: TraceabilityGraph,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AssetHistoryResponse {
    pub asset_id: String,
    pub incidents: Vec<IncidentResponse>,
    pub tasks: Vec<TaskResponse>,
    pub verifications: Vec<VerificationResponse>,
    pub outcomes: Vec<OutcomeResponse>,
    pub total_incidents: usize,
    pub total_reworks: usize,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LocationHistoryResponse {
    pub location_id: String,
    pub incidents: Vec<IncidentResponse>,
    pub tasks: Vec<TaskResponse>,
    pub verifications: Vec<VerificationResponse>,
    pub outcomes: Vec<OutcomeResponse>,
    pub total_incidents: usize,
    pub total_reworks: usize,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RecurrenceInfo {
    pub incident_id: String,
    pub is_repeat: bool,
    pub repeat_count: usize,
    pub prior_incident_ids: Vec<String>,
    pub recurrence_type: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MetricValue {
    pub metric: String,
    pub name: String,
    pub value: Option<f64>,
    pub unit: String,
    pub availability: String,
    pub missing_inputs: Vec<String>,
    pub sample_size: usize,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct OperationsMetricsResponse {
    pub period: String,
    pub scope: Value,
    pub mtta: MetricValue,
    pub mttr: MetricValue,
    pub sla_compliance: MetricValue,
    pub backlog: MetricValue,
    pub repeat_incident_rate: MetricValue,
    pub first_time_right_rate: MetricValue,
    pub verified_closure_rate: MetricValue,
}
