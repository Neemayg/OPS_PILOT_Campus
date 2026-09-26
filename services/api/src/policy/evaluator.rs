use crate::domain::policy::{
    ActionVocabulary, ActorAuthority, PolicyEvaluationInput, PolicyEvaluationResult, PolicyResult,
    RuleTraceItem,
};
use uuid::Uuid;

pub struct PolicyEvaluator;

impl PolicyEvaluator {
    pub fn evaluate(input: &PolicyEvaluationInput) -> PolicyEvaluationResult {
        let eval_id = format!("pol-eval-{}", Uuid::new_v4().to_string()[..8].to_string());
        let mut trace = Vec::new();
        let mut matched_rules = Vec::new();

        let actor_auth = ActorAuthority::from_str(&input.actor_authority);

        // Valid recognized operational routing teams
        let valid_routings = vec![
            "HVAC",
            "Electrical",
            "Plumbing",
            "AV_IT",
            "General_Facilities",
        ];

        // Valid action vocabulary
        let valid_actions = vec![
            "VIEW_INCIDENT",
            "REQUEST_CLARIFICATION",
            "CREATE_TASK",
            "ASSIGN_TASK",
            "NOTIFY_ASSIGNEE",
            "ESCALATE_INCIDENT",
            "CLOSE_INCIDENT",
        ];

        let proposed_action_upper = input.proposed_action.to_uppercase();

        // Determine base required authority for proposed action
        let action_required_auth = match proposed_action_upper.as_str() {
            "CLOSE_INCIDENT" => ActorAuthority::Supervisor,
            "ESCALATE_INCIDENT" => ActorAuthority::Supervisor,
            "ASSIGN_TASK" => ActorAuthority::Technician,
            "CREATE_TASK" => {
                if input.recommended_priority == "HIGH"
                    || input.recommended_priority == "CRITICAL"
                    || input.requires_approval
                {
                    ActorAuthority::Supervisor
                } else {
                    ActorAuthority::Technician
                }
            }
            "NOTIFY_ASSIGNEE" => ActorAuthority::Technician,
            "REQUEST_CLARIFICATION" => ActorAuthority::Student,
            "VIEW_INCIDENT" => ActorAuthority::Student,
            _ => ActorAuthority::Supervisor, // Default safe high authority for unrecognized actions
        };

        // =====================================================================
        // STAGE 1: HARD SAFETY & AUTHORIZATION GATE (IMMUTABLE GUARD)
        // =====================================================================

        // 1. SAFETY & TIER 3 GATE
        let is_safety_gate = input.is_safety_critical || input.is_tier3_action;
        trace.push(RuleTraceItem {
            rule_id: "POL-CAMPUSOPS-SAFETY-001".to_string(),
            description: "Tier 3 & Safety Critical Prohibits Autonomous Execution".to_string(),
            condition: "is_safety_critical == true OR is_tier3_action == true".to_string(),
            observed: format!(
                "safety_critical={}, tier3={}",
                input.is_safety_critical, input.is_tier3_action
            ),
            matched: is_safety_gate,
            effect: "ESCALATE".to_string(),
            required_authority: "FACILITIES_MANAGER".to_string(),
        });

        if is_safety_gate {
            matched_rules.push("POL-CAMPUSOPS-SAFETY-001".to_string());
            return PolicyEvaluationResult {
                evaluation_id: eval_id,
                incident_id: input.incident_id.clone(),
                decision_id: input.decision_id.clone(),
                context_id: input.context_id.clone(),
                policy_version: input.policy_version.clone(),
                result: PolicyResult::Escalate.to_string(),
                permitted_actions: vec![
                    ActionVocabulary::ViewIncident.to_string(),
                    ActionVocabulary::RequestClarification.to_string(),
                    ActionVocabulary::EscalateIncident.to_string(),
                ],
                blocked_actions: vec![
                    ActionVocabulary::CreateTask.to_string(),
                    ActionVocabulary::AssignTask.to_string(),
                    ActionVocabulary::CloseIncident.to_string(),
                ],
                required_authority: ActorAuthority::FacilitiesManager.to_string(),
                matched_rules,
                rule_trace: trace,
                conflict_details: None,
            };
        }

        // 2. ACTION VOCABULARY & ROUTING GATE
        let invalid_action = !valid_actions.contains(&proposed_action_upper.as_str());
        let invalid_routing = !valid_routings.contains(&input.recommended_routing.as_str());
        let is_routing_gate = invalid_action || invalid_routing;

        trace.push(RuleTraceItem {
            rule_id: "POL-CAMPUSOPS-ROUTING-001".to_string(),
            description: "Validate Action Vocabulary & Operational Routing Team".to_string(),
            condition: "proposed_action IN vocabulary AND recommended_routing IN canonical_teams"
                .to_string(),
            observed: format!(
                "action='{}', routing='{}'",
                input.proposed_action, input.recommended_routing
            ),
            matched: is_routing_gate,
            effect: "CLARIFICATION_REQUIRED".to_string(),
            required_authority: "STUDENT".to_string(),
        });

        if is_routing_gate {
            matched_rules.push("POL-CAMPUSOPS-ROUTING-001".to_string());
            return PolicyEvaluationResult {
                evaluation_id: eval_id,
                incident_id: input.incident_id.clone(),
                decision_id: input.decision_id.clone(),
                context_id: input.context_id.clone(),
                policy_version: input.policy_version.clone(),
                result: PolicyResult::ClarificationRequired.to_string(),
                permitted_actions: vec![
                    ActionVocabulary::ViewIncident.to_string(),
                    ActionVocabulary::RequestClarification.to_string(),
                ],
                blocked_actions: vec![input.proposed_action.clone()],
                required_authority: ActorAuthority::Student.to_string(),
                matched_rules,
                rule_trace: trace,
                conflict_details: None,
            };
        }

        // 3. ACTOR AUTHORIZATION GATE (CRITICAL: EXECUTED BEFORE ANY ALLOW CAN BE GRANTED)
        let is_unauthorized = actor_auth < action_required_auth;
        trace.push(RuleTraceItem {
            rule_id: "POL-CAMPUSOPS-AUTH-001".to_string(),
            description: "Validate Actor Authority Level Against Required Level".to_string(),
            condition: "actor_authority >= required_authority".to_string(),
            observed: format!(
                "actor_auth={:?}, req_auth={:?}",
                actor_auth, action_required_auth
            ),
            matched: is_unauthorized,
            effect: "DENY".to_string(),
            required_authority: action_required_auth.to_string(),
        });

        if is_unauthorized {
            matched_rules.push("POL-CAMPUSOPS-AUTH-001".to_string());
            return PolicyEvaluationResult {
                evaluation_id: eval_id,
                incident_id: input.incident_id.clone(),
                decision_id: input.decision_id.clone(),
                context_id: input.context_id.clone(),
                policy_version: input.policy_version.clone(),
                result: PolicyResult::Deny.to_string(),
                permitted_actions: vec![
                    ActionVocabulary::ViewIncident.to_string(),
                    ActionVocabulary::RequestClarification.to_string(),
                ],
                blocked_actions: vec![input.proposed_action.clone()],
                required_authority: action_required_auth.to_string(),
                matched_rules,
                rule_trace: trace,
                conflict_details: None,
            };
        }

        // =====================================================================
        // STAGE 2: OPERATIONAL POLICY CONSTRAINTS & GOVERNANCE
        // =====================================================================

        // 4. MISSING MANDATORY CONTEXT GATE
        if input.has_unresolved_entities {
            trace.push(RuleTraceItem {
                rule_id: "POL-CAMPUSOPS-CONTEXT-001".to_string(),
                description: "Require Confirmed Entity Resolution for Actions".to_string(),
                condition: "has_unresolved_entities == false".to_string(),
                observed: format!("unresolved={}", input.has_unresolved_entities),
                matched: true,
                effect: "CLARIFICATION_REQUIRED".to_string(),
                required_authority: "SUPERVISOR".to_string(),
            });

            matched_rules.push("POL-CAMPUSOPS-CONTEXT-001".to_string());
            return PolicyEvaluationResult {
                evaluation_id: eval_id,
                incident_id: input.incident_id.clone(),
                decision_id: input.decision_id.clone(),
                context_id: input.context_id.clone(),
                policy_version: input.policy_version.clone(),
                result: PolicyResult::ClarificationRequired.to_string(),
                permitted_actions: vec![
                    ActionVocabulary::ViewIncident.to_string(),
                    ActionVocabulary::RequestClarification.to_string(),
                ],
                blocked_actions: vec![input.proposed_action.clone()],
                required_authority: ActorAuthority::Supervisor.to_string(),
                matched_rules,
                rule_trace: trace,
                conflict_details: None,
            };
        }

        // 5. LOW AI CONFIDENCE GATE
        let low_laya_conf = input.laya_confidence < 0.70;
        let low_und_conf = input.understanding_confidence.map_or(false, |c| c < 0.70);
        if low_laya_conf || low_und_conf {
            trace.push(RuleTraceItem {
                rule_id: "POL-CAMPUSOPS-CONF-001".to_string(),
                description: "Require Human Approval for Low AI Confidence Scores (< 0.70)"
                    .to_string(),
                condition: "laya_confidence >= 0.70 AND understanding_confidence >= 0.70"
                    .to_string(),
                observed: format!(
                    "laya_conf={:.2}, und_conf={:?}",
                    input.laya_confidence, input.understanding_confidence
                ),
                matched: true,
                effect: "REQUIRES_APPROVAL".to_string(),
                required_authority: "SUPERVISOR".to_string(),
            });

            matched_rules.push("POL-CAMPUSOPS-CONF-001".to_string());
            return PolicyEvaluationResult {
                evaluation_id: eval_id,
                incident_id: input.incident_id.clone(),
                decision_id: input.decision_id.clone(),
                context_id: input.context_id.clone(),
                policy_version: input.policy_version.clone(),
                result: PolicyResult::RequiresApproval.to_string(),
                permitted_actions: vec![
                    ActionVocabulary::ViewIncident.to_string(),
                    ActionVocabulary::RequestClarification.to_string(),
                ],
                blocked_actions: vec![input.proposed_action.clone()],
                required_authority: ActorAuthority::Supervisor.to_string(),
                matched_rules,
                rule_trace: trace,
                conflict_details: None,
            };
        }

        // 6. HIGH PRIORITY / APPROVAL REQUIREMENT GATE
        let high_priority = input.recommended_priority == "HIGH"
            || input.recommended_priority == "CRITICAL"
            || input.requires_approval
            || input.escalation_level != "NONE";

        if high_priority {
            trace.push(RuleTraceItem {
                rule_id: "POL-CAMPUSOPS-HP-001".to_string(),
                description: "High Urgency / High Priority Requires Supervisor Approval"
                    .to_string(),
                condition:
                    "recommended_priority IN ['HIGH', 'CRITICAL'] OR requires_approval == true"
                        .to_string(),
                observed: format!(
                    "priority='{}', approval={}",
                    input.recommended_priority, input.requires_approval
                ),
                matched: true,
                effect: "REQUIRES_APPROVAL".to_string(),
                required_authority: "SUPERVISOR".to_string(),
            });

            matched_rules.push("POL-CAMPUSOPS-HP-001".to_string());
            return PolicyEvaluationResult {
                evaluation_id: eval_id,
                incident_id: input.incident_id.clone(),
                decision_id: input.decision_id.clone(),
                context_id: input.context_id.clone(),
                policy_version: input.policy_version.clone(),
                result: PolicyResult::RequiresApproval.to_string(),
                permitted_actions: vec![
                    ActionVocabulary::ViewIncident.to_string(),
                    ActionVocabulary::RequestClarification.to_string(),
                    ActionVocabulary::CreateTask.to_string(),
                    ActionVocabulary::AssignTask.to_string(),
                ],
                blocked_actions: vec![],
                required_authority: ActorAuthority::Supervisor.to_string(),
                matched_rules,
                rule_trace: trace,
                conflict_details: None,
            };
        }

        // 7. STAGE 2 NORMAL ALLOW
        trace.push(RuleTraceItem {
            rule_id: "POL-CAMPUSOPS-ALLOW-001".to_string(),
            description: "Permit Standard Low-Risk Operational Workflow Actions".to_string(),
            condition: "all_stage1_and_stage2_checks_passed == true".to_string(),
            observed: "passed".to_string(),
            matched: true,
            effect: "ALLOW".to_string(),
            required_authority: action_required_auth.to_string(),
        });

        matched_rules.push("POL-CAMPUSOPS-ALLOW-001".to_string());
        PolicyEvaluationResult {
            evaluation_id: eval_id,
            incident_id: input.incident_id.clone(),
            decision_id: input.decision_id.clone(),
            context_id: input.context_id.clone(),
            policy_version: input.policy_version.clone(),
            result: PolicyResult::Allow.to_string(),
            permitted_actions: vec![
                ActionVocabulary::ViewIncident.to_string(),
                ActionVocabulary::RequestClarification.to_string(),
                ActionVocabulary::CreateTask.to_string(),
                ActionVocabulary::AssignTask.to_string(),
                ActionVocabulary::NotifyAssignee.to_string(),
            ],
            blocked_actions: vec![],
            required_authority: action_required_auth.to_string(),
            matched_rules,
            rule_trace: trace,
            conflict_details: None,
        }
    }
}
