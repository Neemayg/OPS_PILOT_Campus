use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AutomationLevel {
    Level0Observe,                 // LEVEL 0 — OBSERVE: Pattern detected
    Level1Recommend,               // LEVEL 1 — RECOMMEND: Action proposed
    Level2AutoPrepare,             // LEVEL 2 — AUTO-PREPARE: Action prepared, requires approval
    Level3PolicyAuthorizedExecution, // LEVEL 3 — POLICY-AUTHORIZED: Auto-executed under policy
    Level4HumanRequired,           // LEVEL 4 — HUMAN-REQUIRED: Sensitive/irreversible, human mandatory
}

impl AutomationLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            AutomationLevel::Level0Observe => "LEVEL_0_OBSERVE",
            AutomationLevel::Level1Recommend => "LEVEL_1_RECOMMEND",
            AutomationLevel::Level2AutoPrepare => "LEVEL_2_AUTO_PREPARE",
            AutomationLevel::Level3PolicyAuthorizedExecution => "LEVEL_3_POLICY_AUTHORIZED",
            AutomationLevel::Level4HumanRequired => "LEVEL_4_HUMAN_REQUIRED",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomationRule {
    pub id: String,
    pub rule_name: String,
    pub automation_level: String,
    pub trigger_condition: serde_json::Value,
    pub policy_rule_id: String,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomationExecution {
    pub id: String,
    pub idempotency_key: String,
    pub rule_id: String,
    pub recommendation_id: String,
    pub automation_level: String,
    pub affected_entity_type: String, // "ASSET", "LOCATION", "WORKFLOW"
    pub affected_entity_id: String,
    pub policy_evaluation_id: Option<String>,
    pub task_id: Option<String>,
    pub status: String, // "PREPARED", "PENDING_APPROVAL", "EXECUTING", "COMPLETED", "REJECTED", "FAILED"
    pub triggered_by: String,
    pub approved_by: Option<String>,
    pub evidence_summary: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstitutionalMemoryRecord {
    pub id: String,
    pub entity_type: String, // "ASSET", "LOCATION"
    pub entity_id: String,
    pub intervention_type: String, // "PREVENTIVE_INSPECTION", "LINE_FLUSH", "REPAIR"
    pub status: String,            // "SUCCESSFUL", "FAILED", "PARTIAL"
    pub incidents_resolved: Vec<String>,
    pub sops_referenced: Vec<String>,
    pub details: serde_json::Value,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomationMetrics {
    pub total_recommendations: usize,
    pub auto_prepared_count: usize,
    pub policy_authorized_executed_count: usize,
    pub pending_approval_count: usize,
    pub approved_count: usize,
    pub rejected_count: usize,
    pub duplicate_prevented_count: usize,
    pub approval_rate: f64,
    pub execution_success_rate: f64,
    pub verification_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GovernedAutomationOverviewResponse {
    pub rules: Vec<AutomationRule>,
    pub pending_approvals: Vec<AutomationExecution>,
    pub recent_executions: Vec<AutomationExecution>,
    pub institutional_memories: Vec<InstitutionalMemoryRecord>,
    pub metrics: AutomationMetrics,
}
