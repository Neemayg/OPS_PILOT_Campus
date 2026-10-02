use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum HealthState {
    Healthy,
    Degraded,
    AtRisk,
    Critical,
}

impl ToString for HealthState {
    fn to_string(&self) -> String {
        match self {
            HealthState::Healthy => "HEALTHY".to_string(),
            HealthState::Degraded => "DEGRADED".to_string(),
            HealthState::AtRisk => "AT_RISK".to_string(),
            HealthState::Critical => "CRITICAL".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum FailureHorizon {
    Immediate,
    NearTerm,
    Watch,
    NoSignificantRisk,
    InsufficientData,
}

impl ToString for FailureHorizon {
    fn to_string(&self) -> String {
        match self {
            FailureHorizon::Immediate => "IMMEDIATE".to_string(),
            FailureHorizon::NearTerm => "NEAR_TERM".to_string(),
            FailureHorizon::Watch => "WATCH".to_string(),
            FailureHorizon::NoSignificantRisk => "NO_SIGNIFICANT_RISK".to_string(),
            FailureHorizon::InsufficientData => "INSUFFICIENT_DATA".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DataConfidenceLevel {
    HighConfidence,
    MediumConfidence,
    LowConfidence,
    InsufficientData,
}

impl ToString for DataConfidenceLevel {
    fn to_string(&self) -> String {
        match self {
            DataConfidenceLevel::HighConfidence => "HIGH_CONFIDENCE".to_string(),
            DataConfidenceLevel::MediumConfidence => "MEDIUM_CONFIDENCE".to_string(),
            DataConfidenceLevel::LowConfidence => "LOW_CONFIDENCE".to_string(),
            DataConfidenceLevel::InsufficientData => "INSUFFICIENT_DATA".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryTrend {
    pub metric_name: String,
    pub observation_window_days: i64,
    pub current_mean: f64,
    pub baseline_mean: f64,
    pub slope_rate: f64,
    pub trend_direction: String, // STABLE, INCREMENTAL_DRIFT, RAPID_DEGRADATION, DECREASING
    pub sustained_anomaly_duration_hours: f64,
    pub sample_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetHealth {
    pub asset_id: String,
    pub current_health_state: String, // HEALTHY, DEGRADED, AT_RISK, CRITICAL
    pub contributing_factors: Vec<String>,
    pub observation_window_days: i64,
    pub supporting_evidence: Vec<String>,
    pub freshness_timestamp: String,
    pub confidence_level: String, // HIGH_CONFIDENCE, MEDIUM_CONFIDENCE, LOW_CONFIDENCE, INSUFFICIENT_DATA
    pub tenant_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FailureRiskSignal {
    pub id: String,
    pub asset_id: String,
    pub risk_state: String, // STABLE, ELEVATED, HIGH, CRITICAL
    pub failure_horizon: String, // IMMEDIATE, NEAR_TERM, WATCH, NO_SIGNIFICANT_RISK, INSUFFICIENT_DATA
    pub potential_issue: String,
    pub recommended_next_step: String,
    pub evidence: Vec<String>,
    pub confidence_score: f64,
    pub tenant_id: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PredictiveMaintenanceRecommendation {
    pub id: String,
    pub asset_id: String,
    pub proposed_action: String, // INSPECT, CLEAN, TEST, REPLACE_COMPONENT, SCHEDULE_PREVENTIVE_MAINTENANCE
    pub reasoning: String,
    pub urgency: String, // LOW, MEDIUM, HIGH, CRITICAL
    pub expected_consequence: String,
    pub required_team: String,
    pub required_skill: String,
    pub policy_permissibility: String,
    pub confidence_level: String,
    pub status: String, // PROPOSED, APPROVED, DISPATCHED, REJECTED
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaintenanceHistoryEntry {
    pub id: String,
    pub asset_id: String,
    pub maintenance_type: String, // CORRECTIVE, PREVENTIVE, INSPECTION, OVERHAUL
    pub description: String,
    pub performed_by: String,
    pub verification_outcome: String,
    pub completion_timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhatIfMaintenanceComparisonOption {
    pub option_name: String, // DO_NOTHING, INSPECT, PREVENTIVE_ACTION
    pub description: String,
    pub projected_asset_risk_after_30d: String,
    pub projected_sla_risk: String,
    pub expected_workload_hours: f64,
    pub operational_interruption_level: String,
    pub required_approvals: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhatIfMaintenanceSimulationResult {
    pub asset_id: String,
    pub current_risk_state: String,
    pub options: Vec<WhatIfMaintenanceComparisonOption>,
    pub recommended_option_index: usize,
    pub rationale: String,
    pub important_notice: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PredictiveMaintenanceOverviewResponse {
    pub at_risk_assets_count: i64,
    pub active_failure_risk_signals: Vec<FailureRiskSignal>,
    pub pending_recommendations: Vec<PredictiveMaintenanceRecommendation>,
    pub worsening_trends_summary: Vec<TelemetryTrend>,
    pub confidence_distribution: serde_json::Value,
}
