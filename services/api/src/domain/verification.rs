use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VerificationResultEnum {
    EvidenceIncomplete,
    ReadyForApproval,
    Verified,
    Rejected,
    ReworkRequired,
    VerificationUnavailable,
}

impl VerificationResultEnum {
    pub fn as_str(&self) -> &'static str {
        match self {
            VerificationResultEnum::EvidenceIncomplete => "EVIDENCE_INCOMPLETE",
            VerificationResultEnum::ReadyForApproval => "READY_FOR_APPROVAL",
            VerificationResultEnum::Verified => "VERIFIED",
            VerificationResultEnum::Rejected => "REJECTED",
            VerificationResultEnum::ReworkRequired => "REWORK_REQUIRED",
            VerificationResultEnum::VerificationUnavailable => "VERIFICATION_UNAVAILABLE",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "EVIDENCE_INCOMPLETE" => VerificationResultEnum::EvidenceIncomplete,
            "READY_FOR_APPROVAL" => VerificationResultEnum::ReadyForApproval,
            "VERIFIED" => VerificationResultEnum::Verified,
            "REJECTED" => VerificationResultEnum::Rejected,
            "REWORK_REQUIRED" => VerificationResultEnum::ReworkRequired,
            _ => VerificationResultEnum::VerificationUnavailable,
        }
    }
}

impl ToString for VerificationResultEnum {
    fn to_string(&self) -> String {
        self.as_str().to_string()
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VerificationRuleTraceItem {
    pub rule_id: String,
    pub description: String,
    pub matched: bool,
    pub effect: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct VerificationRow {
    pub id: String,
    pub task_id: String,
    pub incident_id: String,
    pub verifier_id: String,
    pub verifier_role: String,
    pub result: String,
    pub verification_rule_version: String,
    pub rule_trace: String,
    pub evidence_ids: String,
    pub checklist_status: String,
    pub comments: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VerificationRequest {
    pub comments: Option<String>,
    /// Human override of an automated (AI / rule) proof rejection. Requires
    /// facilities-manager authority or higher and a written reason; it never
    /// overrides missing evidence.
    #[serde(default)]
    pub override_reason: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ReworkRequest {
    pub reason: String,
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
    pub checklist_status: serde_json::Value,
    pub comments: Option<String>,
    pub created_at: String,
}

impl From<VerificationRow> for VerificationResponse {
    fn from(row: VerificationRow) -> Self {
        let rule_trace: Vec<VerificationRuleTraceItem> =
            serde_json::from_str(&row.rule_trace).unwrap_or_default();
        let evidence_ids: Vec<String> = serde_json::from_str(&row.evidence_ids).unwrap_or_default();
        let checklist_status: serde_json::Value =
            serde_json::from_str(&row.checklist_status).unwrap_or(serde_json::Value::Null);

        Self {
            id: row.id,
            task_id: row.task_id,
            incident_id: row.incident_id,
            verifier_id: row.verifier_id,
            verifier_role: row.verifier_role,
            result: row.result,
            verification_rule_version: row.verification_rule_version,
            rule_trace,
            evidence_ids,
            checklist_status,
            comments: row.comments,
            created_at: row.created_at,
        }
    }
}
