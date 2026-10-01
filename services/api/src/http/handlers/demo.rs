use crate::audit::log_audit_event;
use crate::config::Config;
use crate::db::DbPool;
use crate::errors::AppError;
use axum::{extract::State, Json};
use chrono::Utc;
use serde_json::{json, Value};
use std::sync::Arc;
use tracing::info;

pub async fn reset_demo_data(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Value>, AppError> {
    info!("Resetting and repopulating demo environment database state...");

    let mut tx = pool.begin().await?;

    sqlx::query("DELETE FROM users").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM audit_events").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM outcomes").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM verifications").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM evidence_analyses").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM evidence").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM task_notifications").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM task_approvals").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM tasks").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM incident_policy_evaluations").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM incident_decisions").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM incident_contexts").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM incident_understandings").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM incidents").execute(&mut *tx).await?;

    tx.commit().await?;

    // Seed canonical 5 operational incidents across diverse lifecycle states
    seed_canonical_data(&pool).await?;

    info!("Demo environment successfully reset and seeded");

    Ok(Json(json!({
        "status": "ok",
        "message": "Demo environment database state reset and canonical dataset populated successfully",
        "environment": "demo_development",
        "seeded_incidents": 5
    })))
}

pub async fn seed_canonical_data(pool: &DbPool) -> Result<(), AppError> {
    let now = Utc::now().to_rfc3339();

    // -----------------------------------------------------------------------
    // Seed Operational Identity Roster
    // -----------------------------------------------------------------------
    let users = vec![
        ("user-01", "Dr. Aris Thorne", "REPORTER", "Academic", "Science Complex"),
        ("user-02", "Priya Sharma", "SUPERVISOR", "Facilities Operations", "Main Campus"),
        ("tech-hvac-01", "Dave Miller", "TECHNICIAN", "HVAC", "Science Complex"),
        ("tech-elec-01", "Sarah Jenkins", "TECHNICIAN", "Electrical", "Main Campus"),
        ("tech-plumb-01", "Carlos Ruiz", "TECHNICIAN", "Plumbing", "Main Campus"),
        ("supervisor-01", "Operations Supervisor", "SUPERVISOR", "Facilities Operations", "Main Campus"),
        ("admin-01", "Facilities Manager", "FACILITIES_MANAGER", "Administration", "Main Campus"),
    ];

    for (uid, uname, urole, uteam, uscope) in users {
        sqlx::query(
            "INSERT OR REPLACE INTO users (id, name, role, team, scope, is_active, created_at) VALUES (?, ?, ?, ?, ?, 1, ?)"
        )
        .bind(uid)
        .bind(uname)
        .bind(urole)
        .bind(uteam)
        .bind(uscope)
        .bind(&now)
        .execute(pool).await?;
    }

    // -----------------------------------------------------------------------
    // Incident 1: OP-112484 — RESOLVED & VERIFIED
    // -----------------------------------------------------------------------
    let inc1_id = "OP-112484";
    sqlx::query(
        "INSERT INTO incidents (id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(inc1_id)
    .bind("AC Unit 204 in Science Building is leaking water heavily.")
    .bind("user-01")
    .bind("LOC-ROOM-204")
    .bind("AST-HVAC-204")
    .bind("resolved")
    .bind(&now)
    .bind(&now)
    .execute(pool).await?;

    sqlx::query(
        "INSERT INTO incident_understandings (id, incident_id, model_provider, model_version, project_id, prompt_version, summary, language, category_candidate, issue_candidate, location_candidate, asset_candidate, structured_payload, confidence, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind("und-112484")
    .bind(inc1_id)
    .bind("google")
    .bind("gemini-2.0-flash")
    .bind("opspilot-prod-01")
    .bind("v1.0")
    .bind("AC Unit 204 in Science Building is leaking water heavily.")
    .bind("en")
    .bind("HVAC")
    .bind("Water Leakage")
    .bind("LOC-ROOM-204")
    .bind("AST-HVAC-204")
    .bind(json!({"category":"HVAC","issue":"Water Leakage"}).to_string())
    .bind(0.95)
    .bind(&now)
    .execute(pool).await?;

    let ctx1_id = "ctx-0ec4b724";
    sqlx::query(
        "INSERT INTO incident_contexts (id, incident_id, context_version, knowledge_version, resolved_entities, relationships, relevant_facts, policies, procedures, people, assets, history, evidence, uncertainties, structured_payload, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(ctx1_id)
    .bind(inc1_id)
    .bind("v1.0")
    .bind("okf-v2")
    .bind(json!(["LOC-ROOM-204", "AST-HVAC-204"]).to_string())
    .bind(json!([]).to_string())
    .bind(json!(["Water leak detected near electrical cabinet"]).to_string())
    .bind(json!(["POL-HVAC-LEAK-01"]).to_string())
    .bind(json!(["SOP-HVAC-DRAIN-CLEAR"]).to_string())
    .bind(json!(["tech-hvac-01"]).to_string())
    .bind(json!(["AST-HVAC-204"]).to_string())
    .bind(json!([]).to_string())
    .bind(json!([]).to_string())
    .bind(json!([]).to_string())
    .bind(json!({}).to_string())
    .bind(&now)
    .execute(pool).await?;

    let dec1_id = "dec-47defd29";
    sqlx::query(
        "INSERT INTO incident_decisions (id, incident_id, context_id, model_provider, model_version, preset_version, recommended_priority, recommended_routing, requires_approval, escalation_level, confidence, reasoning, structured_payload, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(dec1_id)
    .bind(inc1_id)
    .bind(ctx1_id)
    .bind("laya")
    .bind("v1.0")
    .bind("preset-hvac")
    .bind("HIGH")
    .bind("HVAC_MAINTENANCE")
    .bind(1)
    .bind("LEVEL_1")
    .bind(0.92)
    .bind("Active water leak near electrical equipment requires immediate supervisor approval and HVAC dispatch.")
    .bind(json!({}).to_string())
    .bind(&now)
    .execute(pool).await?;

    let pol1_id = "pol-eval-b35cae83";
    sqlx::query(
        "INSERT INTO incident_policy_evaluations (id, incident_id, decision_id, context_id, policy_version, result, permitted_actions, blocked_actions, required_authority, matched_rules, rule_trace, conflict_details, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(pol1_id)
    .bind(inc1_id)
    .bind(dec1_id)
    .bind(ctx1_id)
    .bind("v1.0")
    .bind("APPROVED")
    .bind(json!(["DISPATCH_TECHNICIAN", "APPROVE_TASK"]).to_string())
    .bind(json!([]).to_string())
    .bind("SUPERVISOR")
    .bind(json!(["POL-HVAC-LEAK-01"]).to_string())
    .bind(json!(["Matched HVAC leak policy rule 104"]).to_string())
    .bind(None::<String>)
    .bind(&now)
    .execute(pool).await?;

    let task1_id = "TSK-5DDE94F2";
    sqlx::query(
        "INSERT INTO tasks (id, incident_id, policy_evaluation_id, decision_id, context_id, title, description, assigned_to, assigned_by, required_role, status, created_at, updated_at, started_at, completed_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(task1_id)
    .bind(inc1_id)
    .bind(pol1_id)
    .bind(dec1_id)
    .bind(ctx1_id)
    .bind("Operational Task for Incident OP-112484")
    .bind("Summary: Reported operational issue: AC Unit 204 in Science Building is leaking water heavily.. Routing: HVAC. Priority: HIGH")
    .bind("tech-hvac-01")
    .bind("supervisor-01")
    .bind("HVAC_TECHNICIAN")
    .bind("verified")
    .bind(&now)
    .bind(&now)
    .bind(Some(&now))
    .bind(Some(&now))
    .execute(pool).await?;

    sqlx::query(
        "INSERT INTO task_approvals (id, task_id, incident_id, approver_id, approver_role, approval_status, comments, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind("APP-1FD250F8")
    .bind(task1_id)
    .bind(inc1_id)
    .bind("supervisor-01")
    .bind("SUPERVISOR")
    .bind("APPROVED")
    .bind("Approved via canonical demo seed")
    .bind(&now)
    .execute(pool).await?;

    sqlx::query(
        "INSERT INTO task_notifications (id, task_id, recipient_id, channel, message, created_at) VALUES (?, ?, ?, ?, ?, ?)"
    )
    .bind("NOTIF-9618FE75")
    .bind(task1_id)
    .bind("tech-hvac-01")
    .bind("internal")
    .bind("Task TSK-5DDE94F2 assigned to technician Dave Miller (tech-hvac-01)")
    .bind(&now)
    .execute(pool).await?;

    let ev1_id = "EVD-112484";
    sqlx::query(
        "INSERT INTO evidence (id, task_id, incident_id, submitted_by, evidence_type, storage_reference, mime_type, file_size, checksum, submitted_at, metadata, status) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(ev1_id)
    .bind(task1_id)
    .bind(inc1_id)
    .bind("tech-hvac-01")
    .bind("PHOTO")
    .bind("ac_repaired.jpg")
    .bind("image/jpeg")
    .bind(1024)
    .bind("chk-1234")
    .bind(&now)
    .bind(json!({"checklist":{"drain-cleared":true,"unit-tested":true,"area-safe":true}}).to_string())
    .bind("accepted")
    .execute(pool).await?;

    let ver1_id = "VER-112484";
    sqlx::query(
        "INSERT INTO verifications (id, task_id, incident_id, verifier_id, verifier_role, result, verification_rule_version, rule_trace, evidence_ids, checklist_status, comments, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(ver1_id)
    .bind(task1_id)
    .bind(inc1_id)
    .bind("supervisor-01")
    .bind("SUPERVISOR")
    .bind("VERIFIED")
    .bind("v1.0")
    .bind(json!(["Verification rule VR-HVAC-01 passed"]).to_string())
    .bind(json!([ev1_id]).to_string())
    .bind(json!({"drain-cleared":true,"unit-tested":true}).to_string())
    .bind("Verified via demo seed signoff")
    .bind(&now)
    .execute(pool).await?;

    sqlx::query(
        "INSERT INTO outcomes (id, incident_id, task_id, verification_id, result, resolution_type, resolved_at, resolution_duration_seconds, rework_count, verification_status, actor_id, actor_role, asset_id, location_id, notes, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind("OUT-112484")
    .bind(inc1_id)
    .bind(task1_id)
    .bind(ver1_id)
    .bind("VERIFIED")
    .bind("RESOLVED")
    .bind(&now)
    .bind(300)
    .bind(0)
    .bind("VERIFIED")
    .bind("supervisor-01")
    .bind("SUPERVISOR")
    .bind("AST-HVAC-204")
    .bind("LOC-ROOM-204")
    .bind("AC drain line cleared and unit tested operational")
    .bind(&now)
    .execute(pool).await?;

    log_audit_event(pool, "INCIDENT_CREATED", "incident", inc1_id, "user-01", json!({"status":"reported"})).await?;
    log_audit_event(pool, "TASK_CREATED", "task", task1_id, "supervisor-01", json!({"status":"verified"})).await?;
    log_audit_event(pool, "TASK_VERIFIED", "task", task1_id, "supervisor-01", json!({"status":"verified"})).await?;

    // -----------------------------------------------------------------------
    // Incident 2: OP-445747 — IN_PROGRESS
    // -----------------------------------------------------------------------
    let inc2_id = "OP-445747";
    sqlx::query(
        "INSERT INTO incidents (id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(inc2_id)
    .bind("Elevator B in Main Library is making loud grinding noise.")
    .bind("user-02")
    .bind("LOC-LIB-ELEV-B")
    .bind("AST-ELEV-B")
    .bind("in_progress")
    .bind(&now)
    .bind(&now)
    .execute(pool).await?;

    let ctx2_id = "ctx-445747";
    sqlx::query(
        "INSERT INTO incident_contexts (id, incident_id, context_version, knowledge_version, resolved_entities, relationships, relevant_facts, policies, procedures, people, assets, history, evidence, uncertainties, structured_payload, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(ctx2_id)
    .bind(inc2_id)
    .bind("v1.0")
    .bind("okf-v2")
    .bind(json!(["LOC-LIB-ELEV-B", "AST-ELEV-B"]).to_string())
    .bind(json!([]).to_string())
    .bind(json!(["Loud mechanical noise"]).to_string())
    .bind(json!([]).to_string())
    .bind(json!([]).to_string())
    .bind(json!(["tech-hvac-01"]).to_string())
    .bind(json!(["AST-ELEV-B"]).to_string())
    .bind(json!([]).to_string())
    .bind(json!([]).to_string())
    .bind(json!([]).to_string())
    .bind(json!({}).to_string())
    .bind(&now)
    .execute(pool).await?;

    let dec2_id = "dec-445747";
    sqlx::query(
        "INSERT INTO incident_decisions (id, incident_id, context_id, model_provider, model_version, preset_version, recommended_priority, recommended_routing, requires_approval, escalation_level, confidence, reasoning, structured_payload, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(dec2_id)
    .bind(inc2_id)
    .bind(ctx2_id)
    .bind("laya")
    .bind("v1.0")
    .bind("preset-elevator")
    .bind("HIGH")
    .bind("ELEVATOR_MAINTENANCE")
    .bind(0)
    .bind("LEVEL_1")
    .bind(0.88)
    .bind("Mechanical grinding noise requires technician drive inspection")
    .bind(json!({}).to_string())
    .bind(&now)
    .execute(pool).await?;

    let pol2_id = "pol-445747";
    sqlx::query(
        "INSERT INTO incident_policy_evaluations (id, incident_id, decision_id, context_id, policy_version, result, permitted_actions, blocked_actions, required_authority, matched_rules, rule_trace, conflict_details, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(pol2_id)
    .bind(inc2_id)
    .bind(dec2_id)
    .bind(ctx2_id)
    .bind("v1.0")
    .bind("APPROVED")
    .bind(json!(["DISPATCH_TECHNICIAN"]).to_string())
    .bind(json!([]).to_string())
    .bind("TECHNICIAN")
    .bind(json!([]).to_string())
    .bind(json!([]).to_string())
    .bind(None::<String>)
    .bind(&now)
    .execute(pool).await?;

    let task2_id = "TSK-445747";
    sqlx::query(
        "INSERT INTO tasks (id, incident_id, policy_evaluation_id, decision_id, context_id, title, description, assigned_to, assigned_by, required_role, status, created_at, updated_at, started_at, completed_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(task2_id)
    .bind(inc2_id)
    .bind(pol2_id)
    .bind(dec2_id)
    .bind(ctx2_id)
    .bind("Inspect Elevator Motor Drive")
    .bind("Check bearings and cable tension on Elevator B drive motor")
    .bind("tech-hvac-01")
    .bind("supervisor-01")
    .bind("ELEVATOR_TECHNICIAN")
    .bind("in_progress")
    .bind(&now)
    .bind(&now)
    .bind(Some(&now))
    .bind(None::<String>)
    .execute(pool).await?;

    log_audit_event(pool, "INCIDENT_CREATED", "incident", inc2_id, "user-02", json!({"status":"in_progress"})).await?;
    log_audit_event(pool, "TASK_STARTED", "task", task2_id, "tech-hvac-01", json!({"status":"in_progress"})).await?;

    // -----------------------------------------------------------------------
    // Incident 3: OP-120213 — AWAITING_VERIFICATION (Completed Task)
    // -----------------------------------------------------------------------
    let inc3_id = "OP-120213";
    sqlx::query(
        "INSERT INTO incidents (id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(inc3_id)
    .bind("Chemical spill clean-up in Chemistry Lab 102.")
    .bind("user-03")
    .bind("LOC-CHEM-102")
    .bind("AST-LAB-VENT-01")
    .bind("in_progress")
    .bind(&now)
    .bind(&now)
    .execute(pool).await?;

    let ctx3_id = "ctx-120213";
    sqlx::query(
        "INSERT INTO incident_contexts (id, incident_id, context_version, knowledge_version, resolved_entities, relationships, relevant_facts, policies, procedures, people, assets, history, evidence, uncertainties, structured_payload, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(ctx3_id)
    .bind(inc3_id)
    .bind("v1.0")
    .bind("okf-v2")
    .bind(json!(["LOC-CHEM-102", "AST-LAB-VENT-01"]).to_string())
    .bind(json!([]).to_string())
    .bind(json!(["Chemical spill"]).to_string())
    .bind(json!([]).to_string())
    .bind(json!([]).to_string())
    .bind(json!(["tech-hvac-01"]).to_string())
    .bind(json!(["AST-LAB-VENT-01"]).to_string())
    .bind(json!([]).to_string())
    .bind(json!([]).to_string())
    .bind(json!([]).to_string())
    .bind(json!({}).to_string())
    .bind(&now)
    .execute(pool).await?;

    let dec3_id = "dec-120213";
    sqlx::query(
        "INSERT INTO incident_decisions (id, incident_id, context_id, model_provider, model_version, preset_version, recommended_priority, recommended_routing, requires_approval, escalation_level, confidence, reasoning, structured_payload, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(dec3_id)
    .bind(inc3_id)
    .bind(ctx3_id)
    .bind("laya")
    .bind("v1.0")
    .bind("preset-hazmat")
    .bind("HIGH")
    .bind("HAZMAT_CLEANUP")
    .bind(0)
    .bind("LEVEL_1")
    .bind(0.94)
    .bind("Chemical spill clean-up completed awaiting verification")
    .bind(json!({}).to_string())
    .bind(&now)
    .execute(pool).await?;

    let pol3_id = "pol-120213";
    sqlx::query(
        "INSERT INTO incident_policy_evaluations (id, incident_id, decision_id, context_id, policy_version, result, permitted_actions, blocked_actions, required_authority, matched_rules, rule_trace, conflict_details, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(pol3_id)
    .bind(inc3_id)
    .bind(dec3_id)
    .bind(ctx3_id)
    .bind("v1.0")
    .bind("APPROVED")
    .bind(json!(["DISPATCH_TECHNICIAN"]).to_string())
    .bind(json!([]).to_string())
    .bind("TECHNICIAN")
    .bind(json!([]).to_string())
    .bind(json!([]).to_string())
    .bind(None::<String>)
    .bind(&now)
    .execute(pool).await?;

    let task3_id = "TSK-120213";
    sqlx::query(
        "INSERT INTO tasks (id, incident_id, policy_evaluation_id, decision_id, context_id, title, description, assigned_to, assigned_by, required_role, status, created_at, updated_at, started_at, completed_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(task3_id)
    .bind(inc3_id)
    .bind(pol3_id)
    .bind(dec3_id)
    .bind(ctx3_id)
    .bind("Hazardous Chemical Spill Neutralization")
    .bind("Apply neutralizer and verify exhaust airflow in Chem Lab 102")
    .bind("tech-hvac-01")
    .bind("supervisor-01")
    .bind("HAZMAT_TECHNICIAN")
    .bind("completed")
    .bind(&now)
    .bind(&now)
    .bind(Some(&now))
    .bind(Some(&now))
    .execute(pool).await?;

    let ev3_id = "EVD-120213";
    sqlx::query(
        "INSERT INTO evidence (id, task_id, incident_id, submitted_by, evidence_type, storage_reference, mime_type, file_size, checksum, submitted_at, metadata, status) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(ev3_id)
    .bind(task3_id)
    .bind(inc3_id)
    .bind("tech-hvac-01")
    .bind("PHOTO")
    .bind("chem_spill_cleared.jpg")
    .bind("image/jpeg")
    .bind(2048)
    .bind("chk-5678")
    .bind(&now)
    .bind(json!({"checklist":{"spill-neutralized":true,"air-quality-ok":true}}).to_string())
    .bind("submitted")
    .execute(pool).await?;

    log_audit_event(pool, "INCIDENT_CREATED", "incident", inc3_id, "user-03", json!({"status":"in_progress"})).await?;
    log_audit_event(pool, "TASK_COMPLETED", "task", task3_id, "tech-hvac-01", json!({"status":"completed"})).await?;

    // -----------------------------------------------------------------------
    // Incident 4: OP-774758 — PENDING_APPROVAL
    // -----------------------------------------------------------------------
    let inc4_id = "OP-774758";
    sqlx::query(
        "INSERT INTO incidents (id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(inc4_id)
    .bind("Main Power Substation Transformer 3 high temperature alert.")
    .bind("sys-mon-01")
    .bind("LOC-SUBSTATION-03")
    .bind("AST-XFMR-03")
    .bind("reported")
    .bind(&now)
    .bind(&now)
    .execute(pool).await?;

    let ctx4_id = "ctx-774758";
    sqlx::query(
        "INSERT INTO incident_contexts (id, incident_id, context_version, knowledge_version, resolved_entities, relationships, relevant_facts, policies, procedures, people, assets, history, evidence, uncertainties, structured_payload, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(ctx4_id)
    .bind(inc4_id)
    .bind("v1.0")
    .bind("okf-v2")
    .bind(json!(["LOC-SUBSTATION-03", "AST-XFMR-03"]).to_string())
    .bind(json!([]).to_string())
    .bind(json!(["Transformer temperature exceeding 95C"]).to_string())
    .bind(json!([]).to_string())
    .bind(json!([]).to_string())
    .bind(json!([]).to_string())
    .bind(json!(["AST-XFMR-03"]).to_string())
    .bind(json!([]).to_string())
    .bind(json!([]).to_string())
    .bind(json!([]).to_string())
    .bind(json!({}).to_string())
    .bind(&now)
    .execute(pool).await?;

    let dec4_id = "dec-774758";
    sqlx::query(
        "INSERT INTO incident_decisions (id, incident_id, context_id, model_provider, model_version, preset_version, recommended_priority, recommended_routing, requires_approval, escalation_level, confidence, reasoning, structured_payload, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(dec4_id)
    .bind(inc4_id)
    .bind(ctx4_id)
    .bind("laya")
    .bind("v1.0")
    .bind("preset-substation")
    .bind("CRITICAL")
    .bind("ELECTRICAL_ENGINEERING")
    .bind(1)
    .bind("LEVEL_2")
    .bind(0.96)
    .bind("High temperature alert on primary transformer requires supervisor isolation authorization")
    .bind(json!({}).to_string())
    .bind(&now)
    .execute(pool).await?;

    let pol4_id = "pol-774758";
    sqlx::query(
        "INSERT INTO incident_policy_evaluations (id, incident_id, decision_id, context_id, policy_version, result, permitted_actions, blocked_actions, required_authority, matched_rules, rule_trace, conflict_details, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(pol4_id)
    .bind(inc4_id)
    .bind(dec4_id)
    .bind(ctx4_id)
    .bind("v1.0")
    .bind("REQUIRES_APPROVAL")
    .bind(json!(["REQUEST_APPROVAL"]).to_string())
    .bind(json!(["AUTO_ISOLATE"]).to_string())
    .bind("SUPERVISOR")
    .bind(json!(["POL-ELEC-ISOLATE-01"]).to_string())
    .bind(json!(["Matched high voltage isolation governance rule"]).to_string())
    .bind(None::<String>)
    .bind(&now)
    .execute(pool).await?;

    let task4_id = "TSK-774758";
    sqlx::query(
        "INSERT INTO tasks (id, incident_id, policy_evaluation_id, decision_id, context_id, title, description, assigned_to, assigned_by, required_role, status, created_at, updated_at, started_at, completed_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(task4_id)
    .bind(inc4_id)
    .bind(pol4_id)
    .bind(dec4_id)
    .bind(ctx4_id)
    .bind("Emergency Power Substation Isolation")
    .bind("Isolate Transformer 3 and switch to backup generator")
    .bind(None::<String>)
    .bind("supervisor-01")
    .bind("HIGH_VOLTAGE_SPECIALIST")
    .bind("pending_approval")
    .bind(&now)
    .bind(&now)
    .bind(None::<String>)
    .bind(None::<String>)
    .execute(pool).await?;

    log_audit_event(pool, "INCIDENT_CREATED", "incident", inc4_id, "sys-mon-01", json!({"status":"reported"})).await?;
    log_audit_event(pool, "TASK_CREATED", "task", task4_id, "supervisor-01", json!({"status":"pending_approval"})).await?;

    // -----------------------------------------------------------------------
    // Incident 5: OP-777850 — REPORTED / NEW
    // -----------------------------------------------------------------------
    let inc5_id = "OP-777850";
    sqlx::query(
        "INSERT INTO incidents (id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(inc5_id)
    .bind("Broken exterior door latch at Student Center Main Entrance.")
    .bind("user-04")
    .bind("LOC-STUDENT-CTR")
    .bind("AST-DOOR-ENT-01")
    .bind("reported")
    .bind(&now)
    .bind(&now)
    .execute(pool).await?;

    log_audit_event(pool, "INCIDENT_CREATED", "incident", inc5_id, "user-04", json!({"status":"reported"})).await?;

    Ok(())
}

