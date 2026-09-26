use crate::models::*;
use serde::Serialize;

pub struct Formatter;

impl Formatter {
    pub fn print_json<T: Serialize>(val: &T) {
        let json_str = serde_json::to_string_pretty(val).unwrap_or_else(|_| "{}".to_string());
        println!("{}", json_str);
    }

    pub fn print_header(title: &str) {
        println!("\n================================================================================");
        println!("  OPSPILOT CONTROL PLANE — {}", title.to_uppercase());
        println!("================================================================================");
    }

    pub fn print_section(title: &str) {
        println!("\n--- {} ---", title);
    }

    pub fn print_kv(key: &str, val: &str) {
        println!("  {:22}: {}", key, val);
    }

    pub fn print_incident(inc: &IncidentResponse) {
        Self::print_header(&format!("INCIDENT INSPECTION [{}]", inc.id));
        Self::print_kv("ID", &inc.id);
        Self::print_kv("Status", &inc.status.to_uppercase());
        Self::print_kv("Raw Signal", &inc.raw_signal);
        Self::print_kv("Reporter ID", inc.reporter_id.as_deref().unwrap_or("N/A"));
        Self::print_kv("Location ID", inc.location_id.as_deref().unwrap_or("N/A"));
        Self::print_kv("Asset ID", inc.asset_id.as_deref().unwrap_or("N/A"));
        Self::print_kv("Created At", &inc.created_at);
        Self::print_kv("Updated At", &inc.updated_at);
        println!();
    }

    pub fn print_incident_list(incidents: &[IncidentResponse]) {
        Self::print_header(&format!("INCIDENT COLLECTION ({})", incidents.len()));
        if incidents.is_empty() {
            println!("  No incidents found.");
            return;
        }

        println!("  {:12} {:12} {:20} {:15} {:15}", "ID", "STATUS", "LOCATION", "ASSET", "CREATED AT");
        println!("  ------------------------------------------------------------------------------");
        for inc in incidents {
            println!(
                "  {:12} {:12} {:20} {:15} {:15}",
                inc.id,
                inc.status.to_uppercase(),
                inc.location_id.as_deref().unwrap_or("-"),
                inc.asset_id.as_deref().unwrap_or("-"),
                &inc.created_at[..10]
            );
        }
        println!();
    }

    pub fn print_understanding(und: &UnderstandingResponse) {
        Self::print_header(&format!("GEMINI SIGNAL UNDERSTANDING [{}]", und.incident_id));
        Self::print_kv("Understanding ID", &und.id);
        Self::print_kv("Incident ID", &und.incident_id);
        Self::print_kv("AI Model Provider", &und.model_provider);
        Self::print_kv("Model Version", &und.model_version);
        Self::print_kv("Language Identified", &und.language);
        Self::print_kv("Confidence Score", &format!("{:.2}", und.confidence));
        Self::print_kv("Extracted Summary", &und.summary);
        let loc_str = und.location_candidate.as_ref().map(|v| v.to_string()).unwrap_or_else(|| "N/A".to_string());
        let ast_str = und.asset_candidate.as_ref().map(|v| v.to_string()).unwrap_or_else(|| "N/A".to_string());
        Self::print_kv("Location Candidate", &loc_str);
        Self::print_kv("Asset Candidate", &ast_str);
        Self::print_kv("Issue Candidate", und.issue_candidate.as_deref().unwrap_or("N/A"));
        println!();
    }

    pub fn print_context(ctx: &ContextResponse) {
        Self::print_header(&format!("OPERATIONAL CONTEXT BUNDLE [{}]", ctx.incident_id));
        Self::print_kv("Context ID", &ctx.id);
        Self::print_kv("Incident ID", &ctx.incident_id);
        Self::print_kv("Context Version", &ctx.context_version);
        Self::print_kv("Knowledge Version", &ctx.knowledge_version);
        Self::print_kv("Created At", &ctx.created_at);

        Self::print_section("Resolved Entities");
        println!("{}", serde_json::to_string_pretty(&ctx.resolved_entities).unwrap_or_default());

        Self::print_section("Relevant Procedures / SOPs");
        println!("{}", serde_json::to_string_pretty(&ctx.procedures).unwrap_or_default());

        Self::print_section("Identified Uncertainties");
        println!("{}", serde_json::to_string_pretty(&ctx.uncertainties).unwrap_or_default());
        println!();
    }

    pub fn print_decision(dec: &DecisionResponse) {
        Self::print_header(&format!("LAYA OPERATIONAL DECISION [{}]", dec.incident_id));
        println!("  [AI RECOMMENDATION — NOT FINAL DECISION]");
        Self::print_kv("Decision ID", &dec.id);
        Self::print_kv("Incident ID", &dec.incident_id);
        Self::print_kv("Model Provider", &dec.model_provider);
        Self::print_kv("Model / Engine", &dec.model_version);
        Self::print_kv("Preset Version", &dec.preset_version);

        let rec = &dec.recommendation;
        Self::print_kv("Recommended Priority", &rec.recommended_priority);
        Self::print_kv("Recommended Routing", &rec.recommended_routing);
        Self::print_kv("Requires Approval", &rec.requires_approval.to_string());
        Self::print_kv("Escalation Level", &rec.escalation_level);
        Self::print_kv("Model Confidence", &format!("{:.2}", rec.confidence));
        Self::print_kv("Engine Reasoning", &rec.reasoning);
        println!();
    }

    pub fn print_policy(pol: &PolicyEvaluationResponse) {
        Self::print_header(&format!("DETERMINISTIC POLICY EVALUATION [{}]", pol.incident_id));
        Self::print_kv("Evaluation ID", &pol.id);
        Self::print_kv("Incident ID", &pol.incident_id);
        Self::print_kv("Policy Result", &pol.result);
        Self::print_kv("Required Authority", &pol.required_authority);
        Self::print_kv("Policy Version", &pol.policy_version);
        Self::print_kv("Permitted Actions", &pol.permitted_actions.join(", "));
        Self::print_kv("Blocked Actions", &pol.blocked_actions.join(", "));
        Self::print_kv("Matched Rules", &pol.matched_rules.join(", "));

        Self::print_section("Rule Execution Trace");
        for trace in &pol.rule_trace {
            let status_mark = if trace.matched { "✓ MATCH" } else { "✗ SKIP " };
            println!("  [{}] {} ({}) -> effect={} authority={}", status_mark, trace.description, trace.rule_id, trace.effect, trace.required_authority);
        }
        println!();
    }

    pub fn print_task(t: &TaskResponse) {
        Self::print_header(&format!("OPERATIONAL TASK [{}]", t.id));
        Self::print_kv("Task ID", &t.id);
        Self::print_kv("Incident ID", &t.incident_id);
        Self::print_kv("Status", &t.status.to_uppercase());
        Self::print_kv("Title", &t.title);
        Self::print_kv("Description", &t.description);
        Self::print_kv("Required Role", &t.required_role);
        Self::print_kv("Assigned To", t.assigned_to.as_deref().unwrap_or("Unassigned"));
        Self::print_kv("Assigned By", t.assigned_by.as_deref().unwrap_or("N/A"));
        Self::print_kv("Created At", &t.created_at);
        Self::print_kv("Started At", t.started_at.as_deref().unwrap_or("N/A"));
        Self::print_kv("Completed At", t.completed_at.as_deref().unwrap_or("N/A"));

        if !t.approvals.is_empty() {
            Self::print_section("Approvals");
            for app in &t.approvals {
                println!("  - [{}] By {} ({}) at {}: {}", app.approval_status, app.approver_id, app.approver_role, app.created_at, app.comments.as_deref().unwrap_or("No comments"));
            }
        }
        println!();
    }

    pub fn print_task_list(tasks: &[TaskResponse]) {
        Self::print_header(&format!("TASK LIST ({})", tasks.len()));
        if tasks.is_empty() {
            println!("  No tasks found.");
            return;
        }

        println!("  {:12} {:12} {:20} {:20} {:15}", "ID", "STATUS", "INCIDENT ID", "ASSIGNED TO", "REQUIRED ROLE");
        println!("  ------------------------------------------------------------------------------");
        for t in tasks {
            println!(
                "  {:12} {:12} {:20} {:20} {:15}",
                t.id,
                t.status.to_uppercase(),
                t.incident_id,
                t.assigned_to.as_deref().unwrap_or("Unassigned"),
                t.required_role
            );
        }
        println!();
    }

    pub fn print_evidence_list(evidence_list: &[EvidenceResponse]) {
        Self::print_header(&format!("SUBMITTED TASK EVIDENCE ({})", evidence_list.len()));
        if evidence_list.is_empty() {
            println!("  No evidence submitted for task.");
            return;
        }

        for ev in evidence_list {
            println!("\n  Evidence ID : {}", ev.id);
            println!("  Type        : {}", ev.evidence_type);
            println!("  Submitted By: {}", ev.submitted_by);
            println!("  MIME Type   : {}", ev.mime_type);
            println!("  File Size   : {} bytes", ev.file_size);
            println!("  SHA256 Hash : {}", ev.checksum);
            println!("  Submitted At: {}", ev.submitted_at);

            if let Some(ana) = &ev.analysis {
                println!("  AI Analysis :");
                println!("    Observations : {:?}", ana.observations);
                println!("    Completion   : {:?}", ana.completion_cues);
                println!("    Risk Cues    : {:?}", ana.risk_cues);
                println!("    Contradiction: {:?}", ana.contradictions);
                println!("    Confidence   : {:.2}", ana.confidence);
            }
        }
        println!();
    }

    pub fn print_verification(v: &VerificationResponse) {
        Self::print_header(&format!("VERIFICATION ENGINE RESULT [{}]", v.task_id));
        Self::print_kv("Verification ID", &v.id);
        Self::print_kv("Task ID", &v.task_id);
        Self::print_kv("Incident ID", &v.incident_id);
        Self::print_kv("Verification Result", &v.result);
        Self::print_kv("Verifier ID", &v.verifier_id);
        Self::print_kv("Verifier Role", &v.verifier_role);
        Self::print_kv("Rule Version", &v.verification_rule_version);
        Self::print_kv("Comments", v.comments.as_deref().unwrap_or("None"));

        Self::print_section("Rule Verification Trace");
        for trace in &v.rule_trace {
            let mark = if trace.matched { "✓ PASS" } else { "✗ FAIL" };
            println!("  [{}] {} -> {}", mark, trace.rule_id, trace.description);
        }
        println!();
    }

    pub fn print_outcome(o: &OutcomeResponse) {
        Self::print_header(&format!("VERIFIED INCIDENT OUTCOME [{}]", o.incident_id));
        Self::print_kv("Outcome ID", &o.id);
        Self::print_kv("Incident ID", &o.incident_id);
        Self::print_kv("Task ID", &o.task_id);
        Self::print_kv("Verification ID", &o.verification_id);
        Self::print_kv("Outcome Result", &o.result);
        Self::print_kv("Resolution Type", &o.resolution_type);
        Self::print_kv("Resolved At", &o.resolved_at);
        Self::print_kv("Duration (Sec)", &o.resolution_duration_seconds.map(|d| d.to_string()).unwrap_or_else(|| "N/A".to_string()));
        Self::print_kv("Rework Loops", &o.rework_count.to_string());
        Self::print_kv("Verification Status", &o.verification_status);
        Self::print_kv("Verified By", &format!("{} ({})", o.actor_id, o.actor_role));
        Self::print_kv("Asset ID", o.asset_id.as_deref().unwrap_or("N/A"));
        Self::print_kv("Location ID", o.location_id.as_deref().unwrap_or("N/A"));
        println!();
    }

    pub fn print_replay(replay: &IncidentReplayResponse) {
        Self::print_header(&format!("AUDIT REPLAY TIMELINE [{}]", replay.incident_id));
        Self::print_kv("Incident ID", &replay.incident_id);
        Self::print_kv("Timeline Version", &replay.timeline_version);
        Self::print_kv("Current State", &replay.current_state.to_uppercase());

        Self::print_section("Chronological Operational Lifecycle");
        for (i, ev) in replay.events.iter().enumerate() {
            println!(
                "  {:2}. [{}] {:25} by {:15} (Resource: {}:{})",
                i + 1,
                &ev.timestamp[11..19],
                ev.event_type,
                ev.actor_id,
                ev.resource_type,
                ev.resource_id
            );
        }

        Self::print_section("Traceability Chain");
        let t = &replay.traceability;
        println!("  Incident   : {}", t.incident_id);
        println!("  Understand : {}", t.understanding_id.as_deref().unwrap_or("N/A"));
        println!("  Context    : {}", t.context_id.as_deref().unwrap_or("N/A"));
        println!("  Decision   : {}", t.decision_id.as_deref().unwrap_or("N/A"));
        println!("  Policy     : {}", t.policy_evaluation_id.as_deref().unwrap_or("N/A"));
        println!("  Tasks      : {:?}", t.task_ids);
        println!("  Evidence   : {:?}", t.evidence_ids);
        println!("  Verif      : {:?}", t.verification_ids);
        println!("  Outcome    : {}", t.outcome_id.as_deref().unwrap_or("N/A"));
        println!();
    }

    pub fn print_metrics(m: &OperationsMetricsResponse) {
        Self::print_header("OPERATIONAL METRICS FOUNDATION");
        Self::print_kv("Period", &m.period);

        let print_m = |met: &MetricValue| {
            let val_str = match met.value {
                Some(v) => format!("{:.2} {}", v, met.unit),
                None => format!("N/A (insufficient data: {:?})", met.missing_inputs),
            };
            println!("  {:26}: {} [Status: {}, Samples: {}]", met.name, val_str, met.availability, met.sample_size);
        };

        print_m(&m.mtta);
        print_m(&m.mttr);
        print_m(&m.sla_compliance);
        print_m(&m.backlog);
        print_m(&m.repeat_incident_rate);
        print_m(&m.first_time_right_rate);
        print_m(&m.verified_closure_rate);
        println!();
    }
}
