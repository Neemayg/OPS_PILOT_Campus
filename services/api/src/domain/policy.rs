use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PolicyResult {
    Allow,
    RequiresApproval,
    Deny,
    Escalate,
    ClarificationRequired,
    PolicyConflict,
    PolicyUnavailable,
}

impl ToString for PolicyResult {
    fn to_string(&self) -> String {
        match self {
            PolicyResult::Allow => "ALLOW".to_string(),
            PolicyResult::RequiresApproval => "REQUIRES_APPROVAL".to_string(),
            PolicyResult::Deny => "DENY".to_string(),
            PolicyResult::Escalate => "ESCALATE".to_string(),
            PolicyResult::ClarificationRequired => "CLARIFICATION_REQUIRED".to_string(),
            PolicyResult::PolicyConflict => "POLICY_CONFLICT".to_string(),
            PolicyResult::PolicyUnavailable => "POLICY_UNAVAILABLE".to_string(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ActionVocabulary {
    ViewIncident,
    RequestClarification,
    CreateTask,
    AssignTask,
    NotifyAssignee,
    EscalateIncident,
    CloseIncident,
}

impl ToString for ActionVocabulary {
    fn to_string(&self) -> String {
        match self {
            ActionVocabulary::ViewIncident => "VIEW_INCIDENT".to_string(),
            ActionVocabulary::RequestClarification => "REQUEST_CLARIFICATION".to_string(),
            ActionVocabulary::CreateTask => "CREATE_TASK".to_string(),
            ActionVocabulary::AssignTask => "ASSIGN_TASK".to_string(),
            ActionVocabulary::NotifyAssignee => "NOTIFY_ASSIGNEE".to_string(),
            ActionVocabulary::EscalateIncident => "ESCALATE_INCIDENT".to_string(),
            ActionVocabulary::CloseIncident => "CLOSE_INCIDENT".to_string(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, PartialOrd)]
pub enum ActorAuthority {
    Student = 0,
    Technician = 1,
    Supervisor = 2,
    FacilitiesManager = 3,
    EmergencyManager = 4,
    System = 5,
}

impl ActorAuthority {
    pub fn from_str(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "TECHNICIAN" | "HVAC_TECHNICIAN" => ActorAuthority::Technician,
            "SUPERVISOR" => ActorAuthority::Supervisor,
            "FACILITIES_MANAGER" | "TRIAGE_MANAGER" | "MANAGER" | "DEPARTMENT_MANAGER" => ActorAuthority::FacilitiesManager,
            "EMERGENCY" | "EMERGENCY_MANAGER" | "ADMIN" => ActorAuthority::EmergencyManager,
            "SYSTEM" => ActorAuthority::System,
            _ => ActorAuthority::Student,
        }
    }

    pub fn to_string(&self) -> String {
        match self {
            ActorAuthority::Student => "STUDENT".to_string(),
            ActorAuthority::Technician => "TECHNICIAN".to_string(),
            ActorAuthority::Supervisor => "SUPERVISOR".to_string(),
            ActorAuthority::FacilitiesManager => "FACILITIES_MANAGER".to_string(),
            ActorAuthority::EmergencyManager => "EMERGENCY_MANAGER".to_string(),
            ActorAuthority::System => "SYSTEM".to_string(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum RiskTier {
    Tier0, // Suggest only
    Tier1, // Reversible low risk
    Tier2, // Execute with approval
    Tier3, // Safety critical / never autonomous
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
pub struct PolicyEvaluationInput {
    pub incident_id: String,
    pub decision_id: String,
    pub context_id: String,
    pub actor_id: String,
    pub actor_authority: String,
    pub proposed_action: String,
    pub recommended_priority: String,
    pub recommended_routing: String,
    pub requires_approval: bool,
    pub escalation_level: String,
    pub laya_confidence: f64,
    pub understanding_confidence: Option<f64>,
    pub is_safety_critical: bool,
    pub is_tier3_action: bool,
    pub has_unresolved_entities: bool,
    pub policy_version: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PolicyEvaluationResult {
    pub evaluation_id: String,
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
}

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct IncidentPolicyEvaluationRow {
    pub id: String,
    pub incident_id: String,
    pub decision_id: String,
    pub context_id: String,
    pub policy_version: String,
    pub result: String,
    pub permitted_actions: String, // JSON string
    pub blocked_actions: String,   // JSON string
    pub required_authority: String,
    pub matched_rules: String, // JSON string
    pub rule_trace: String,    // JSON string
    pub conflict_details: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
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
