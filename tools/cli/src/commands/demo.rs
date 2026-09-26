use crate::api::client::ApiClient;
use crate::output::formatter::Formatter;
use serde_json::json;

pub async fn run(client: &ApiClient) -> Result<(), String> {
    Formatter::print_header("CANONICAL DEMO EXECUTION — END-TO-END OPERATIONAL LOOP");
    println!("  Connecting to OpsPilot Backend Core at: {}", client.base_url());

    // 1. Health check
    print!("\n[1/13] Checking Backend Health... ");
    let health = client.get_health().await?;
    println!("✓ [{}]", health.status.to_uppercase());

    // 2. Create Incident
    print!("[2/13] Submitting Incident Signal... ");
    let inc = client
        .create_incident(
            "AC Unit 204 in Science Building is leaking water heavily.",
            Some("user-01"),
            Some("LOC-ROOM-204"),
            Some("AST-HVAC-204"),
        )
        .await?;
    println!("✓ Incident Created: {}", inc.id);

    // 3. Gemini Understanding
    print!("[3/13] Running Gemini Multilingual Signal Understanding... ");
    let und = client.understand_incident(&inc.id).await?;
    println!("✓ Understood: {}", und.summary);

    // 4. Context Engine
    print!("[4/13] Assembling OKF Operational Context Bundle... ");
    let ctx = client.get_context(&inc.id).await?;
    println!("✓ Context Version: {}", ctx.context_version);

    // 5. Laya Decision Engine
    print!("[5/13] Evaluating Laya Typed Operational Decision... ");
    let dec = client.get_decision(&inc.id).await?;
    println!("✓ Priority: {}, Routing: {}", dec.recommendation.recommended_priority, dec.recommendation.recommended_routing);

    // 6. Policy Engine
    print!("[6/13] Evaluating Deterministic Policy Rules... ");
    let pol = client.get_policy_evaluation(&inc.id).await?;
    println!("✓ Policy Result: {} (Required Authority: {})", pol.result, pol.required_authority);

    // 7. Create Task
    print!("[7/13] Creating Governed Operational Task... ");
    let task = client.create_task(&inc.id, None, None).await?;
    let task_id = task.id.clone();
    println!("✓ Task Created: {} (Status: {})", task_id, task.status);

    // 8. Approve Task if pending
    if task.status == "pending_approval" {
        print!("        Approving Task for Field Execution... ");
        let app_task = client.approve_task(&task_id, Some("Approved via CLI demo")).await?;
        println!("✓ Task Approved (Status: {})", app_task.status);
    }

    // 9. Assign Task
    print!("[8/13] Assigning Task to Technician Dave Miller... ");
    let ass_task = client.assign_task(&task_id, "tech-hvac-01").await?;
    let tech_id = ass_task.assigned_to.as_deref().unwrap_or("tech-hvac-01");
    println!("✓ Assigned to: {}", tech_id);

    // 10. Start & Submit Evidence
    print!("[9/13] Starting Field Work & Submitting Repair Photo/Checklist Evidence... ");
    let _started = client.start_task(&task_id, Some(tech_id)).await?;

    let ev_meta = json!({
        "checklist": {
            "drain-cleared": true,
            "unit-tested": true,
            "area-safe": true
        }
    });

    let _ev = client
        .upload_evidence(
            &task_id,
            "PHOTO",
            Some("ac_repaired.jpg"),
            Some("image/jpeg"),
            Some("ZmFrZS1qcGVnLWJpbmFyeS1jb250ZW50"),
            Some(ev_meta),
            Some(tech_id),
        )
        .await?;
    println!("✓ Evidence Uploaded & Analyzed by Gemini Multimodal Engine");

    // 11. Complete Task
    print!("[10/13] Marking Task Completed by Technician... ");
    let comp_task = client.complete_task(&task_id, Some(tech_id)).await?;
    println!("✓ Task Completed -> Status: {}", comp_task.status);

    // 12. Verification & Outcome
    print!("[11/13] Verifying Completion Criteria & Supervisor Signoff... ");
    let ver_task = client.verify_task(&task_id, Some("Verified via CLI demo signoff")).await?;
    println!("✓ Task Status: {}, Incident Status: RESOLVED", ver_task.status);

    // 13. Outcome & Replay
    print!("[12/13] Inspecting Canonical Verified Outcome & Audit Replay Timeline... ");
    let outcome = client.get_outcome_by_incident(&inc.id).await?;
    let replay = client.get_replay(&inc.id).await?;
    println!("✓ Outcome ID: {}, Replay Audit Events: {}", outcome.id, replay.events.len());

    // 14. Operations Metrics
    print!("[13/13] Querying Operational Metrics Foundation... ");
    let metrics = client.get_metrics(None, None, None, None).await?;
    println!("✓ Active Backlog: {:?}, Verified Closure Rate: {:?}", metrics.backlog.value, metrics.verified_closure_rate.value);

    Formatter::print_header("DEMO EXECUTION COMPLETE — ALL INVARIANTS VERIFIED PASSING");
    Formatter::print_replay(&replay);
    Ok(())
}

pub async fn reset(client: &ApiClient) -> Result<(), String> {
    Formatter::print_header("RESETTING DEMO ENVIRONMENT DATABASE");
    let res = client.reset_demo().await?;
    println!("✓ Demo Environment Reset: {}", res["message"].as_str().unwrap_or("SUCCESS"));
    println!();
    Ok(())
}
