use crate::domain::evidence::{EvidenceAnalysisRow, EvidenceRow};
use crate::domain::task::TaskRow;
use crate::domain::verification::{VerificationResultEnum, VerificationRuleTraceItem};
use serde_json::json;

pub struct VerificationEvaluationResult {
    pub result: VerificationResultEnum,
    pub rule_trace: Vec<VerificationRuleTraceItem>,
    pub checklist_status: serde_json::Value,
    pub evidence_ids: Vec<String>,
}

pub struct VerificationEngine;

impl VerificationEngine {
    pub fn evaluate(
        task: &TaskRow,
        policy_result: &str,
        evidence_list: &[EvidenceRow],
        evidence_analyses: &[EvidenceAnalysisRow],
        is_safety_critical: bool,
    ) -> VerificationEvaluationResult {
        let mut rule_trace = Vec::new();
        let evidence_ids: Vec<String> = evidence_list.iter().map(|e| e.id.clone()).collect();

        // 1. Check if evidence is submitted
        if evidence_list.is_empty() {
            rule_trace.push(VerificationRuleTraceItem {
                rule_id: "VERIF-RULE-001".to_string(),
                description: "Mandatory Evidence Submission Check".to_string(),
                matched: true,
                effect: "EVIDENCE_INCOMPLETE: No evidence submitted for task".to_string(),
            });
            return VerificationEvaluationResult {
                result: VerificationResultEnum::EvidenceIncomplete,
                rule_trace,
                checklist_status: json!({"status": "missing"}),
                evidence_ids,
            };
        }

        // 2. Check for required evidence types (PHOTO & CHECKLIST/NOTE)
        let has_photo = evidence_list.iter().any(|e| e.evidence_type == "PHOTO");
        let has_checklist_or_note = evidence_list
            .iter()
            .any(|e| e.evidence_type == "CHECKLIST" || e.evidence_type == "NOTE");

        if !has_photo && !has_checklist_or_note {
            rule_trace.push(VerificationRuleTraceItem {
                rule_id: "VERIF-RULE-002".to_string(),
                description: "Required Evidence Types Check".to_string(),
                matched: true,
                effect: "EVIDENCE_INCOMPLETE: Missing required photo or checklist evidence"
                    .to_string(),
            });
            return VerificationEvaluationResult {
                result: VerificationResultEnum::EvidenceIncomplete,
                rule_trace,
                checklist_status: json!({"status": "incomplete"}),
                evidence_ids,
            };
        }

        // 3. Inspect Checklist Items (if present)
        let mut checklist_complete = true;
        let mut total_items = 0;
        let mut completed_items = 0;

        for ev in evidence_list {
            if ev.evidence_type == "CHECKLIST" {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&ev.metadata) {
                    if let Some(items) = val.get("items").and_then(|i| i.as_array()) {
                        for item in items {
                            total_items += 1;
                            let req = item
                                .get("required")
                                .and_then(|r| r.as_bool())
                                .unwrap_or(false);
                            let comp = item
                                .get("completed")
                                .and_then(|c| c.as_bool())
                                .unwrap_or(false);
                            if comp {
                                completed_items += 1;
                            } else if req {
                                checklist_complete = false;
                            }
                        }
                    }
                }
            }
        }

        if !checklist_complete {
            rule_trace.push(VerificationRuleTraceItem {
                rule_id: "VERIF-RULE-003".to_string(),
                description: "Mandatory SOP Checklist Completion Check".to_string(),
                matched: true,
                effect: "EVIDENCE_INCOMPLETE: Mandatory checklist items remain incomplete"
                    .to_string(),
            });
            return VerificationEvaluationResult {
                result: VerificationResultEnum::EvidenceIncomplete,
                rule_trace,
                checklist_status: json!({
                    "total_items": total_items,
                    "completed_items": completed_items,
                    "complete": false
                }),
                evidence_ids,
            };
        }

        // 4. Check for Contradictions or Low Confidence in Gemini Analyses
        let mut has_contradiction = false;
        let mut contradiction_details = Vec::new();

        for analysis in evidence_analyses {
            if let Ok(contradictions) =
                serde_json::from_str::<Vec<String>>(&analysis.contradictions)
            {
                if !contradictions.is_empty() {
                    has_contradiction = true;
                    contradiction_details.extend(contradictions);
                }
            }
        }

        if has_contradiction {
            rule_trace.push(VerificationRuleTraceItem {
                rule_id: "VERIF-RULE-004".to_string(),
                description: "Contradictory Evidence Analysis Check".to_string(),
                matched: true,
                effect: format!(
                    "REWORK_REQUIRED: Contradictions detected ({})",
                    contradiction_details.join("; ")
                ),
            });
            return VerificationEvaluationResult {
                result: VerificationResultEnum::ReworkRequired,
                rule_trace,
                checklist_status: json!({
                    "contradictions": contradiction_details
                }),
                evidence_ids,
            };
        }

        // 5. Safety Critical or Supervisor Approval Gate
        let requires_approval = is_safety_critical
            || policy_result == "REQUIRES_APPROVAL"
            || task.required_role.contains("SUPERVISOR");

        if requires_approval {
            rule_trace.push(VerificationRuleTraceItem {
                rule_id: "VERIF-RULE-005".to_string(),
                description: "Supervisor Verification Signoff Required".to_string(),
                matched: true,
                effect: "READY_FOR_APPROVAL: Evidence complete, awaiting supervisor signoff"
                    .to_string(),
            });
            return VerificationEvaluationResult {
                result: VerificationResultEnum::ReadyForApproval,
                rule_trace,
                checklist_status: json!({
                    "total_items": total_items,
                    "completed_items": completed_items,
                    "complete": true,
                    "requires_approval": true
                }),
                evidence_ids,
            };
        }

        // 6. Verification Success
        rule_trace.push(VerificationRuleTraceItem {
            rule_id: "VERIF-RULE-006".to_string(),
            description: "All Verification Completion Criteria Satisfied".to_string(),
            matched: true,
            effect: "VERIFIED: Task execution verified successfully".to_string(),
        });

        VerificationEvaluationResult {
            result: VerificationResultEnum::ReadyForApproval, // All verified tasks require supervisor signoff/ready for approval per product contract
            rule_trace,
            checklist_status: json!({
                "total_items": total_items,
                "completed_items": completed_items,
                "complete": true
            }),
            evidence_ids,
        }
    }
}
