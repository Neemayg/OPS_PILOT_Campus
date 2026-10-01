use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationalFeedbackRecord {
    pub id: String,
    pub incident_id: String,
    pub recommendation_type: String, // category_extraction, entity_resolution, routing, priority, sla_dispatch, automation
    pub ai_recommendation: String,
    pub human_decision: String, // ACCEPTED, MODIFIED, REJECTED, OVERRIDDEN, NOT_APPLICABLE
    pub human_modified_choice: Option<String>,
    pub reason_code: Option<String>, // wrong_team, wrong_priority, insufficient_context, unavailable_technician, policy_constraint, data_quality_issue, recommendation_useful, other
    pub reason_notes: Option<String>,
    pub execution_result: Option<String>,
    pub verification_result: Option<String>,
    pub final_outcome: Option<String>,
    pub resolution_time_minutes: Option<f64>,
    pub model_version: String,
    pub prompt_version: String,
    pub tenant_id: String,
    pub recorded_by: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendationQualityMetrics {
    pub id: String,
    pub target_name: String, // category_extraction, issue_extraction, entity_resolution, priority_recommendation, assignment_recommendation, sla_risk_recommendation, automation_recommendation
    pub total_recommendations: i64,
    pub accepted_count: i64,
    pub modified_count: i64,
    pub rejected_count: i64,
    pub fallback_count: i64,
    pub human_correction_count: i64,
    pub acceptance_rate: f64,
    pub modification_rate: f64,
    pub rejection_rate: f64,
    pub avg_resolution_minutes: f64,
    pub sla_adherence_rate: f64,
    pub avg_latency_ms: f64,
    pub last_updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionJourneyStep {
    pub step_name: String, // RECOMMENDED, WHY, POLICY_GATE, HUMAN_ACTION, EXECUTION, VERIFIED_OUTCOME
    pub title: String,
    pub description: String,
    pub actor: String,
    pub status: String,
    pub metadata: serde_json::Value,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionJourney {
    pub incident_id: String,
    pub what_opspilot_recommended: String,
    pub why_it_recommended_it: String,
    pub what_policy_allowed: String,
    pub what_human_changed: String,
    pub what_actually_happened: String,
    pub verified_outcome: String,
    pub timeline: Vec<DecisionJourneyStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningSignal {
    pub id: String,
    pub signal_type: String, // repeated_incorrect_entity, repeated_manual_reassignment, repeated_priority_correction, recurring_sla_false_positive, recurring_routing_modification, successful_pattern
    pub description: String,
    pub affected_workflow: String,
    pub frequency: i64,
    pub observation_window_days: i64,
    pub confidence: f64,
    pub tenant_id: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImprovementProposal {
    pub id: String,
    pub signal_id: Option<String>,
    pub title: String,
    pub description: String,
    pub evidence: String,
    pub affected_workflow: String,
    pub frequency: i64,
    pub observation_window: String,
    pub confidence: f64,
    pub supporting_records: Vec<String>,
    pub recommended_improvement: String,
    pub expected_effect: String,
    pub risk_score: f64,
    pub status: String, // PENDING, ACCEPTED, REJECTED, ROLLED_BACK
    pub reviewed_by: Option<String>,
    pub reviewed_at: Option<String>,
    pub review_notes: Option<String>,
    pub tenant_id: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionedConfiguration {
    pub id: String,
    pub config_key: String,
    pub category: String, // alias_mapping, entity_resolution_rule, routing_preference, escalation_threshold, recommendation_threshold, recurring_pattern_threshold
    pub config_value: String,
    pub version: i64,
    pub proposal_id: Option<String>,
    pub approved_by: String,
    pub status: String, // ACTIVE, SUPERSEDED, ROLLED_BACK
    pub tenant_id: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelEvalSuite {
    pub id: String,
    pub suite_name: String,
    pub model_provider: String,
    pub model_version: String,
    pub prompt_version: String,
    pub baseline_version: String,
    pub total_cases: i64,
    pub passed_cases: i64,
    pub failed_cases: i64,
    pub accuracy_score: f64,
    pub latency_ms: f64,
    pub regression_detected: bool,
    pub evaluation_metrics: serde_json::Value,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionExperiment {
    pub id: String,
    pub experiment_name: String,
    pub strategy_a: String,
    pub strategy_b: String,
    pub traffic_split: f64,
    pub tenant_id: String,
    pub status: String, // ACTIVE, PAUSED, COMPLETED
    pub metrics_a: serde_json::Value,
    pub metrics_b: serde_json::Value,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfflineFeedbackQueueItem {
    pub id: String,
    pub device_id: String,
    pub incident_id: String,
    pub feedback_payload: serde_json::Value,
    pub sync_status: String, // PENDING, SYNCED, REJECTED
    pub synced_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitFeedbackRequest {
    pub incident_id: String,
    pub recommendation_type: String,
    pub ai_recommendation: String,
    pub human_decision: String,
    pub human_modified_choice: Option<String>,
    pub reason_code: Option<String>,
    pub reason_notes: Option<String>,
    pub recorded_by: String,
    pub tenant_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewProposalRequest {
    pub action: String, // ACCEPT, REJECT, ROLLBACK
    pub reviewed_by: String,
    pub notes: Option<String>,
    pub tenant_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProposalRequest {
    pub title: String,
    pub description: String,
    pub evidence: String,
    pub affected_workflow: String,
    pub recommended_improvement: String,
    pub expected_effect: String,
    pub risk_score: f64,
    pub tenant_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateExperimentRequest {
    pub experiment_name: String,
    pub strategy_a: String,
    pub strategy_b: String,
    pub traffic_split: Option<f64>,
    pub tenant_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncOfflineFeedbackRequest {
    pub device_id: String,
    pub items: Vec<SubmitFeedbackRequest>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningOverviewResponse {
    pub overall_acceptance_rate: f64,
    pub total_feedback_count: i64,
    pub quality_metrics: Vec<RecommendationQualityMetrics>,
    pub active_signals: Vec<LearningSignal>,
    pub pending_proposals: Vec<ImprovementProposal>,
    pub active_configurations: Vec<VersionedConfiguration>,
    pub latest_eval_suite: Option<ModelEvalSuite>,
    pub active_experiments: Vec<DecisionExperiment>,
}
