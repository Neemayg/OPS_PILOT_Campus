use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum CorrelationState {
    Unrelated,
    PossibleCorrelation,
    Correlated,
    Fused,
    RequiresReview,
}

impl ToString for CorrelationState {
    fn to_string(&self) -> String {
        match self {
            CorrelationState::Unrelated => "UNRELATED".to_string(),
            CorrelationState::PossibleCorrelation => "POSSIBLE_CORRELATION".to_string(),
            CorrelationState::Correlated => "CORRELATED".to_string(),
            CorrelationState::Fused => "FUSED".to_string(),
            CorrelationState::RequiresReview => "REQUIRES_REVIEW".to_string(),
        }
    }
}

impl From<&str> for CorrelationState {
    fn from(s: &str) -> Self {
        match s {
            "POSSIBLE_CORRELATION" => CorrelationState::PossibleCorrelation,
            "CORRELATED" => CorrelationState::Correlated,
            "FUSED" => CorrelationState::Fused,
            "REQUIRES_REVIEW" => CorrelationState::RequiresReview,
            _ => CorrelationState::Unrelated,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationFactorScore {
    pub factor_name: String, // asset_match, location_match, temporal_proximity, semantic_similarity, subsystem_match
    pub score: f64,          // 0.0 to 1.0
    pub weight: f64,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalCorrelation {
    pub id: String,
    pub primary_signal_id: String,
    pub secondary_signal_id: String,
    pub primary_incident_id: Option<String>,
    pub secondary_incident_id: Option<String>,
    pub correlation_state: String, // UNRELATED, POSSIBLE_CORRELATION, CORRELATED, FUSED, REQUIRES_REVIEW
    pub overall_confidence: f64,
    pub factor_scores: Vec<CorrelationFactorScore>,
    pub reasoning: String,
    pub tenant_id: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceSignalSummary {
    pub signal_id: String,
    pub channel: String, // whatsapp, email, iot, pwa, cli
    pub sender: String,
    pub raw_content: String,
    pub normalized_summary: String,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FusedIncident {
    pub id: String,
    pub primary_incident_id: String,
    pub fused_title: String,
    pub fused_description: String,
    pub affected_asset_id: Option<String>,
    pub location_id: Option<String>,
    pub priority: String,
    pub status: String,
    pub signal_count: i64,
    pub source_channels: Vec<String>,
    pub source_signals: Vec<SourceSignalSummary>,
    pub correlation_confidence: f64,
    pub governance_status: String, // AUTO_FUSED, PENDING_APPROVAL, APPROVED, REJECTED
    pub tenant_id: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventCluster {
    pub id: String,
    pub cluster_name: String, // e.g. BLOCK B HVAC EVENT
    pub primary_subsystem: String,
    pub location_id: String,
    pub active_incident_ids: Vec<String>,
    pub total_signals: i64,
    pub source_channels: Vec<String>,
    pub affected_assets: Vec<String>,
    pub first_signal_at: String,
    pub last_signal_at: String,
    pub risk_level: String, // LOW, MEDIUM, HIGH, CRITICAL
    pub tenant_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RootCauseHypothesis {
    pub id: String,
    pub cluster_id: String,
    pub hypothesis_title: String,
    pub rationale: String,
    pub supporting_evidence: Vec<String>,
    pub confidence_score: f64,
    pub recommended_action: String,
    pub requires_independent_verification: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationTimelineStep {
    pub timestamp: String,
    pub event_type: String, // SIGNAL_RECEIVED, CORRELATION_DETECTED, FUSION_PROPOSED, INCIDENT_FUSED, HUMAN_TRIAGE, TASK_ASSIGNED
    pub channel: Option<String>,
    pub actor: String,
    pub description: String,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhatIfCorrelationResult {
    pub scenario_name: String,
    pub candidate_signal_ids: Vec<String>,
    pub projected_fused_priority: String,
    pub projected_sla_remaining_mins: i64,
    pub duplicate_reduction_count: i64,
    pub projected_workload_impact: String,
    pub policy_permissibility: String,
    pub confidence_score: f64,
    pub important_notice: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationMetrics {
    pub total_correlations_evaluated: i64,
    pub total_fused_incidents: i64,
    pub correlation_rate: f64,
    pub fusion_rate: f64,
    pub false_merge_rate: f64,
    pub missed_correlation_rate: f64,
    pub human_confirmation_rate: f64,
    pub human_rejection_rate: f64,
    pub avg_signals_per_fused_incident: f64,
    pub avg_triage_time_reduction_pct: f64,
    pub last_updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitFusionReviewRequest {
    pub correlation_id: String,
    pub human_decision: String, // APPROVE_MERGE, REJECT_MERGE, KEEP_SEPARATE
    pub reviewed_by: String,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunWhatIfCorrelationRequest {
    pub signal_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationOverviewResponse {
    pub active_clusters: Vec<EventCluster>,
    pub pending_fusion_reviews: Vec<SignalCorrelation>,
    pub recent_fused_incidents: Vec<FusedIncident>,
    pub metrics: CorrelationMetrics,
}
