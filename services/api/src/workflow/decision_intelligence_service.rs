use crate::db::DbPool;
use crate::domain::decision_intelligence::*;
use crate::errors::AppError;
use crate::workflow::predictive_service::PredictiveOperationsService;
use chrono::Utc;
use serde_json::json;
use tracing::info;
use uuid::Uuid;

/// Phase 18 — Decision Intelligence Service
///
/// Combines incident state, SLA data, workload, historical context, and
/// dependency awareness to produce explainable routing and dispatch
/// recommendations. All output is advisory; the Rust Policy Engine and
/// human supervisors retain final authority.
pub struct DecisionIntelligenceService;

impl DecisionIntelligenceService {
    // -----------------------------------------------------------------------
    // Decision Context Assembly
    // -----------------------------------------------------------------------

    /// Assemble the full decision context for an incident from authoritative state.
    pub async fn assemble_decision_context(
        pool: &DbPool,
        incident_id: &str,
    ) -> Result<DecisionContext, AppError> {
        // 1. Load incident
        let inc = sqlx::query_as::<_, (String, String, Option<String>, Option<String>, String)>(
            "SELECT id, raw_signal, location_id, asset_id, status FROM incidents WHERE id = ?",
        )
        .bind(incident_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("INCIDENT_NOT_FOUND: {}", incident_id)))?;

        // 2. Load SLA data from active task on this incident
        // Compute elapsed as integer minutes from created_at using SQLite
        let task_row = sqlx::query_as::<_, (Option<String>, Option<String>, Option<i64>)>(
            "SELECT id, assigned_to, CAST((julianday('now') - julianday(created_at)) * 1440 AS INTEGER) FROM tasks WHERE incident_id = ? AND status NOT IN ('completed', 'verified') LIMIT 1",
        )
        .bind(incident_id)
        .fetch_optional(pool)
        .await
        .unwrap_or(None);

        let (assigned_technician_id, sla_remaining_minutes, sla_risk_level) =
            match &task_row {
                Some((_, tech_id, elapsed)) => {
                    let sla_target = 240i64;
                    let remaining = elapsed.map(|e| sla_target - e).unwrap_or(sla_target);
                    let risk = if remaining < 30 {
                        "HIGH"
                    } else if remaining < 60 {
                        "MEDIUM"
                    } else {
                        "LOW"
                    };
                    (tech_id.clone(), Some(remaining), risk.to_string())
                }
                None => (None, None, "NONE".to_string()),
            };

        // 3. Load technician workload if assigned
        let (tech_name, tech_active_tasks) = if let Some(tid) = &assigned_technician_id {
            let name = sqlx::query_scalar::<_, String>(
                "SELECT name FROM users WHERE id = ?",
            )
            .bind(tid)
            .fetch_optional(pool)
            .await
            .unwrap_or(None)
            .unwrap_or_else(|| tid.clone());

            let active: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM tasks WHERE assigned_to = ? AND status NOT IN ('completed', 'verified')",
            )
            .bind(tid)
            .fetch_one(pool)
            .await
            .unwrap_or(0);

            (Some(name), active as usize)
        } else {
            (None, 0)
        };

        // 4. Asset recurrence count
        let asset_recurrence = if let Some(asset_id) = &inc.3 {
            sqlx::query_scalar::<_, i64>(
                "SELECT COUNT(*) FROM incidents WHERE asset_id = ? AND id != ?",
            )
            .bind(asset_id)
            .bind(incident_id)
            .fetch_one(pool)
            .await
            .unwrap_or(0) as usize
        } else {
            0
        };

        let asset_risk = if asset_recurrence >= 3 {
            "CRITICAL"
        } else if asset_recurrence >= 1 {
            "ELEVATED"
        } else {
            "NORMAL"
        };

        // 5. Workload snapshot
        let workload = Self::build_workload_snapshot(pool).await;

        // 6. Dependency alerts
        let dependencies = Self::detect_dependencies(pool, incident_id, &inc.3).await;

        // 7. Historical resolution time (institutional memory)
        let hist_resolution = if let Some(asset_id) = &inc.3 {
            sqlx::query_scalar::<_, Option<f64>>(
                "SELECT resolution_minutes FROM decision_feedback WHERE recommended_action LIKE ? AND outcome = 'SUCCESSFUL' ORDER BY created_at DESC LIMIT 1",
            )
            .bind(format!("%{}%", asset_id))
            .fetch_optional(pool)
            .await
            .unwrap_or(None)
            .flatten()
        } else {
            None
        };

        let now = Utc::now().to_rfc3339();
        let ctx = DecisionContext {
            context_id: format!("dctx-{}", Uuid::new_v4()),
            incident_id: incident_id.to_string(),
            incident_raw_signal: inc.1,
            incident_priority: "P2".to_string(),
            sla_remaining_minutes,
            sla_risk_level,
            location_id: inc.2,
            asset_id: inc.3.clone(),
            asset_recurrence_count: asset_recurrence,
            asset_risk_level: asset_risk.to_string(),
            assigned_technician_id,
            assigned_technician_name: tech_name,
            assigned_technician_active_tasks: tech_active_tasks,
            team_workload_snapshot: workload,
            dependency_alerts: dependencies,
            historical_resolution_minutes: hist_resolution,
            recurrence_pattern_id: None,
            approval_required: true,
            policy_rule_ids: vec!["POL-DISPATCH-01".to_string()],
            assembled_at: now,
        };

        info!("Assembled DecisionContext {} for incident {}", ctx.context_id, incident_id);
        Ok(ctx)
    }

    // -----------------------------------------------------------------------
    // Smart Routing Recommendation
    // -----------------------------------------------------------------------

    pub async fn recommend_routing(
        pool: &DbPool,
        incident_id: &str,
    ) -> Result<RoutingRecommendation, AppError> {
        // Idempotency — return existing PROPOSED recommendation if present
        let existing = sqlx::query_as::<_, (String,)>(
            "SELECT id FROM routing_recommendations WHERE incident_id = ? AND status = 'PROPOSED' ORDER BY created_at DESC LIMIT 1",
        )
        .bind(incident_id)
        .fetch_optional(pool)
        .await?;

        if let Some((existing_id,)) = existing {
            return Self::get_routing_recommendation(pool, &existing_id).await;
        }

        let ctx = Self::assemble_decision_context(pool, incident_id).await?;

        // Select best technician from workload snapshot
        let (recommended_id, recommended_name, recommended_team, why_bullets, alternatives) =
            Self::select_best_assignee(&ctx);

        let requires_approval = ctx.approval_required
            || ctx.sla_risk_level == "HIGH"
            || ctx.asset_risk_level == "CRITICAL";

        let explanation = DecisionExplanation {
            what: format!(
                "Assign {} to incident {}",
                recommended_name.as_deref().unwrap_or(&recommended_team.as_deref().unwrap_or("team queue").to_string()),
                incident_id
            ),
            why: why_bullets,
            evidence: vec![
                format!("Asset recurrence count: {}", ctx.asset_recurrence_count),
                format!("SLA risk level: {}", ctx.sla_risk_level),
                format!("Asset risk level: {}", ctx.asset_risk_level),
                ctx.historical_resolution_minutes
                    .map(|m| format!("Historical resolution time on similar assets: {:.0} min", m))
                    .unwrap_or_else(|| "No historical resolution data available for this asset".to_string()),
            ],
            constraints: ctx.dependency_alerts.iter().map(|d| d.description.clone()).collect(),
            alternatives_summary: alternatives.iter()
                .map(|a| a.assignee_name.as_deref().unwrap_or(a.team.as_deref().unwrap_or("team queue")).to_string())
                .collect::<Vec<_>>()
                .join(", "),
            policy: "POL-DISPATCH-01 — Occupied-room HVAC policy v3".to_string(),
            confidence: 0.82,
            expected_effect: format!(
                "Incident dispatched to capable technician with available capacity. SLA outcome depends on asset complexity and dependencies."
            ),
        };

        let now = Utc::now().to_rfc3339();
        let rec_id = format!("rrec-{}", Uuid::new_v4());

        sqlx::query(
            "INSERT INTO routing_recommendations (id, incident_id, recommended_assignee_id, recommended_assignee_name, recommended_team, confidence, explanation, alternatives, policy_constraint, requires_approval, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'PROPOSED', ?, ?)"
        )
        .bind(&rec_id)
        .bind(incident_id)
        .bind(&recommended_id)
        .bind(&recommended_name)
        .bind(&recommended_team)
        .bind(0.82f64)
        .bind(serde_json::to_string(&explanation).unwrap_or_default())
        .bind(serde_json::to_string(&alternatives).unwrap_or_default())
        .bind("POL-DISPATCH-01")
        .bind(requires_approval as i64)
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await?;

        info!("Created RoutingRecommendation {} for incident {}", rec_id, incident_id);

        Ok(RoutingRecommendation {
            recommendation_id: rec_id,
            incident_id: incident_id.to_string(),
            recommended_assignee_id: recommended_id,
            recommended_assignee_name: recommended_name,
            recommended_team,
            confidence: 0.82,
            explanation,
            alternatives,
            policy_constraint: "POL-DISPATCH-01".to_string(),
            requires_approval,
            status: "PROPOSED".to_string(),
            accepted_by: None,
            human_decision: None,
            created_at: now.clone(),
            updated_at: now,
        })
    }

    pub async fn get_routing_recommendation(
        pool: &DbPool,
        rec_id: &str,
    ) -> Result<RoutingRecommendation, AppError> {
        let row = sqlx::query_as::<_, (String, String, Option<String>, Option<String>, Option<String>, f64, String, String, String, i64, String, Option<String>, Option<String>, String, String)>(
            "SELECT id, incident_id, recommended_assignee_id, recommended_assignee_name, recommended_team, confidence, explanation, alternatives, policy_constraint, requires_approval, status, accepted_by, human_decision, created_at, updated_at FROM routing_recommendations WHERE id = ?"
        )
        .bind(rec_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("ROUTING_REC_NOT_FOUND: {}", rec_id)))?;

        let explanation: DecisionExplanation = serde_json::from_str(&row.6).unwrap_or_else(|_| DecisionExplanation {
            what: String::new(), why: vec![], evidence: vec![], constraints: vec![],
            alternatives_summary: String::new(), policy: String::new(),
            confidence: 0.0, expected_effect: String::new(),
        });
        let alternatives: Vec<RoutingAlternative> = serde_json::from_str(&row.7).unwrap_or_default();

        Ok(RoutingRecommendation {
            recommendation_id: row.0,
            incident_id: row.1,
            recommended_assignee_id: row.2,
            recommended_assignee_name: row.3,
            recommended_team: row.4,
            confidence: row.5,
            explanation,
            alternatives,
            policy_constraint: row.8,
            requires_approval: row.9 == 1,
            status: row.10,
            accepted_by: row.11,
            human_decision: row.12,
            created_at: row.13,
            updated_at: row.14,
        })
    }

    pub async fn list_routing_recommendations(
        pool: &DbPool,
    ) -> Result<Vec<RoutingRecommendation>, AppError> {
        let ids: Vec<(String,)> = sqlx::query_as(
            "SELECT id FROM routing_recommendations ORDER BY created_at DESC LIMIT 50"
        )
        .fetch_all(pool)
        .await
        .unwrap_or_default();

        let mut results = Vec::new();
        for (id,) in ids {
            if let Ok(r) = Self::get_routing_recommendation(pool, &id).await {
                results.push(r);
            }
        }
        Ok(results)
    }

    /// Record human decision on a routing recommendation
    pub async fn record_routing_decision(
        pool: &DbPool,
        rec_id: &str,
        human_decision: &str, // "ACCEPTED", "MODIFIED", "REJECTED"
        modified_to: Option<&str>,
        recorded_by: &str,
    ) -> Result<RoutingRecommendation, AppError> {
        let status = match human_decision {
            "ACCEPTED" => "ACCEPTED",
            "REJECTED" => "REJECTED",
            _ => "MODIFIED",
        };
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            "UPDATE routing_recommendations SET status = ?, accepted_by = ?, human_decision = ?, updated_at = ? WHERE id = ?"
        )
        .bind(status)
        .bind(recorded_by)
        .bind(human_decision)
        .bind(&now)
        .bind(rec_id)
        .execute(pool)
        .await?;

        // Write feedback record for future decision quality evaluation
        sqlx::query(
            "INSERT INTO decision_feedback (id, incident_id, recommendation_id, recommendation_type, recommended_action, human_decision, human_modified_to, recorded_by, created_at) SELECT ?, incident_id, id, 'ROUTING', 'ASSIGN', ?, ?, ?, ? FROM routing_recommendations WHERE id = ?"
        )
        .bind(format!("dfb-{}", Uuid::new_v4()))
        .bind(human_decision)
        .bind(modified_to)
        .bind(recorded_by)
        .bind(&now)
        .bind(rec_id)
        .execute(pool)
        .await?;

        Self::get_routing_recommendation(pool, rec_id).await
    }

    // -----------------------------------------------------------------------
    // SLA-Aware Dispatch
    // -----------------------------------------------------------------------

    pub async fn recommend_sla_dispatch(
        pool: &DbPool,
        incident_id: &str,
    ) -> Result<SlaDispatchRecommendation, AppError> {
        let ctx = Self::assemble_decision_context(pool, incident_id).await?;

        let remaining = ctx.sla_remaining_minutes.unwrap_or(240);
        let sla_target = 240i64;

        let (action, reasoning, evidence) = if remaining < 30 {
            (
                "SUPERVISOR_REVIEW",
                format!(
                    "Incident {} has {} minutes remaining on SLA. {} Currently assigned to {}. Immediate supervisor review required.",
                    incident_id,
                    remaining,
                    if ctx.assigned_technician_active_tasks > 3 {
                        format!("Assigned technician has {} active tasks — capacity constraint.", ctx.assigned_technician_active_tasks)
                    } else {
                        "Capacity is adequate but SLA window is critical.".to_string()
                    },
                    ctx.assigned_technician_name.as_deref().unwrap_or("unassigned")
                ),
                vec![
                    format!("SLA remaining: {} min (target: {} min)", remaining, sla_target),
                    format!("Technician active tasks: {}", ctx.assigned_technician_active_tasks),
                    format!("Asset risk level: {}", ctx.asset_risk_level),
                ],
            )
        } else if remaining < 60 {
            (
                "EXPEDITE",
                format!(
                    "Incident {} has {} minutes remaining. Recommend expediting current assignment or reassignment if technician has >2 active tasks.",
                    incident_id, remaining
                ),
                vec![
                    format!("SLA remaining: {} min", remaining),
                    format!("Current active tasks on assignee: {}", ctx.assigned_technician_active_tasks),
                ],
            )
        } else if ctx.assigned_technician_active_tasks > 4 {
            (
                "REASSIGN",
                format!(
                    "Assigned technician has {} active tasks — workload concentration risk. Recommend reassignment to available technician before SLA pressure increases.",
                    ctx.assigned_technician_active_tasks
                ),
                vec![
                    format!("Assignee active tasks: {}", ctx.assigned_technician_active_tasks),
                    format!("Available technicians: {}", ctx.team_workload_snapshot.available_technicians.join(", ")),
                ],
            )
        } else {
            (
                "ACKNOWLEDGE",
                format!(
                    "Incident {} is within SLA window ({} min remaining). Current assignment appears adequate.",
                    incident_id, remaining
                ),
                vec![format!("SLA remaining: {} min", remaining)],
            )
        };

        let requires_approval = action == "REASSIGN" || ctx.asset_risk_level == "CRITICAL";
        let now = Utc::now().to_rfc3339();
        let rec_id = format!("sla-{}", Uuid::new_v4());

        sqlx::query(
            "INSERT INTO sla_dispatch_recommendations (id, incident_id, sla_remaining_minutes, sla_target_minutes, risk_level, recommended_action, recommended_assignee_id, reasoning, evidence, policy_constraint, requires_approval, status, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'PROPOSED', ?)"
        )
        .bind(&rec_id)
        .bind(incident_id)
        .bind(remaining)
        .bind(sla_target)
        .bind(&ctx.sla_risk_level)
        .bind(&action)
        .bind(&ctx.assigned_technician_id)
        .bind(&reasoning)
        .bind(serde_json::to_string(&evidence).unwrap_or_default())
        .bind("POL-SLA-DISPATCH-01")
        .bind(requires_approval as i64)
        .bind(&now)
        .execute(pool)
        .await?;

        info!("Created SlaDispatchRecommendation {} for incident {}", rec_id, incident_id);

        Ok(SlaDispatchRecommendation {
            recommendation_id: rec_id,
            incident_id: incident_id.to_string(),
            sla_remaining_minutes: remaining,
            sla_target_minutes: sla_target,
            risk_level: ctx.sla_risk_level,
            recommended_action: action.to_string(),
            recommended_assignee_id: ctx.assigned_technician_id,
            reasoning,
            evidence,
            policy_constraint: "POL-SLA-DISPATCH-01".to_string(),
            requires_approval,
            status: "PROPOSED".to_string(),
            created_at: now,
        })
    }

    pub async fn list_sla_dispatch_recommendations(
        pool: &DbPool,
    ) -> Result<Vec<SlaDispatchRecommendation>, AppError> {
        let rows = sqlx::query_as::<_, (String, String, i64, i64, String, String, Option<String>, String, String, String, i64, String, String)>(
            "SELECT id, incident_id, sla_remaining_minutes, sla_target_minutes, risk_level, recommended_action, recommended_assignee_id, reasoning, evidence, policy_constraint, requires_approval, status, created_at FROM sla_dispatch_recommendations ORDER BY created_at DESC LIMIT 20"
        )
        .fetch_all(pool)
        .await
        .unwrap_or_default();

        Ok(rows.into_iter().map(|r| {
            let evidence: Vec<String> = serde_json::from_str(&r.8).unwrap_or_default();
            SlaDispatchRecommendation {
                recommendation_id: r.0,
                incident_id: r.1,
                sla_remaining_minutes: r.2,
                sla_target_minutes: r.3,
                risk_level: r.4,
                recommended_action: r.5,
                recommended_assignee_id: r.6,
                reasoning: r.7,
                evidence,
                policy_constraint: r.9,
                requires_approval: r.10 == 1,
                status: r.11,
                created_at: r.12,
            }
        }).collect())
    }

    // -----------------------------------------------------------------------
    // What-If Analysis — ANALYSIS ONLY, zero state mutation
    // -----------------------------------------------------------------------

    pub async fn run_what_if(
        pool: &DbPool,
        query: WhatIfQuery,
    ) -> Result<WhatIfAnalysis, AppError> {
        let ctx = Self::assemble_decision_context(pool, &query.incident_id).await?;

        let (consequences, sla_risk, workload_impact, permissibility, blocking) =
            match query.scenario_type.as_str() {
                "REASSIGN_TO_TEAM" => {
                    let team = query.hypothetical_team.as_deref().unwrap_or("HVAC Team");
                    let avail = &ctx.team_workload_snapshot.available_technicians;
                    let conseqs = vec![
                        format!("Incident would be routed to {} queue.", team),
                        format!("Queue currently has {} available technicians.", avail.len()),
                        if ctx.sla_remaining_minutes.unwrap_or(999) < 60 {
                            format!("WARNING: SLA has {} min remaining — team queue may not respond in time.", ctx.sla_remaining_minutes.unwrap_or(0))
                        } else {
                            "SLA window allows team queue routing.".to_string()
                        },
                    ];
                    let sla = if ctx.sla_risk_level == "HIGH" { "HIGH" } else { "MEDIUM" };
                    ("MODERATE_DELAY_POSSIBLE".to_string(), sla.to_string(), "REDISTRIBUTED".to_string(), "PERMITTED".to_string(), vec![])
                },
                "DELAY_SLA_TASK" => {
                    let delay = query.delay_minutes.unwrap_or(30);
                    let remaining = ctx.sla_remaining_minutes.unwrap_or(240);
                    let conseqs = vec![
                        format!("Delaying task by {} minutes.", delay),
                        format!("SLA remaining after delay: {} min.", remaining - delay),
                    ];
                    let (sla, perm, blocking) = if remaining - delay < 0 {
                        ("BREACH_PROJECTED".to_string(), "BLOCKED_BY_POLICY".to_string(), vec!["POL-SLA-01: SLA breach projected".to_string()])
                    } else if remaining - delay < 30 {
                        ("CRITICAL".to_string(), "REQUIRES_APPROVAL".to_string(), vec![])
                    } else {
                        ("ELEVATED".to_string(), "PERMITTED".to_string(), vec![])
                    };
                    (format!("SLA breach likely if delay exceeds {} min", remaining), sla, "UNCHANGED".to_string(), perm, blocking)
                },
                "PARALLEL_DISPATCH" => (
                    "Two technicians dispatched simultaneously — risk of duplicate work.".to_string(),
                    ctx.sla_risk_level.clone(),
                    "INCREASED".to_string(),
                    "REQUIRES_APPROVAL".to_string(),
                    vec!["POL-DISPATCH-01: Parallel dispatch requires supervisor authorization".to_string()],
                ),
                _ => (
                    "Scenario not recognized — analysis cannot be completed.".to_string(),
                    "UNKNOWN".to_string(),
                    "UNKNOWN".to_string(),
                    "UNKNOWN".to_string(),
                    vec![],
                ),
            };

        let now = Utc::now().to_rfc3339();
        let scenario_id = format!("wif-{}", Uuid::new_v4());

        sqlx::query(
            "INSERT INTO what_if_analyses (id, incident_id, scenario_type, scenario_description, projected_consequences, projected_sla_risk, projected_workload_impact, policy_permissibility, blocking_constraints, confidence, requested_by, analyzed_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(&scenario_id)
        .bind(&query.incident_id)
        .bind(&query.scenario_type)
        .bind(format!("What if: {}", query.scenario_type))
        .bind(serde_json::to_string(&consequences).unwrap_or_default())
        .bind(&sla_risk)
        .bind(&workload_impact)
        .bind(&permissibility)
        .bind(serde_json::to_string(&blocking).unwrap_or_default())
        .bind(0.75f64)
        .bind(&query.requested_by)
        .bind(&now)
        .execute(pool)
        .await?;

        info!("Ran WhatIfAnalysis {} for incident {} — NO STATE MUTATED", scenario_id, query.incident_id);

        Ok(WhatIfAnalysis {
            scenario_id,
            incident_id: query.incident_id,
            scenario_type: query.scenario_type,
            scenario_description: "AI-assisted scenario analysis. No operational state was modified.".to_string(),
            projected_consequences: vec![consequences],
            projected_sla_risk: sla_risk,
            projected_workload_impact: workload_impact,
            policy_permissibility: permissibility,
            blocking_constraints: blocking,
            confidence: 0.75,
            important_notice: "THIS IS AN ANALYSIS ONLY. NO STATE WAS MODIFIED.".to_string(),
            analyzed_at: now,
        })
    }

    // -----------------------------------------------------------------------
    // Decision Intelligence Overview
    // -----------------------------------------------------------------------

    pub async fn get_overview(pool: &DbPool) -> Result<DecisionIntelligenceOverview, AppError> {
        // Gather all open incidents to build attention items
        let open_incidents = sqlx::query_as::<_, (String, Option<String>, Option<String>)>(
            "SELECT id, location_id, asset_id FROM incidents WHERE status NOT IN ('resolved', 'closed', 'CLOSED') ORDER BY created_at DESC LIMIT 20",
        )
        .fetch_all(pool)
        .await
        .unwrap_or_default();

        let mut attention_items: Vec<DecisionAttentionItem> = Vec::new();

        for (inc_id, _loc, _asset) in &open_incidents {
            // SLA risks
            let sla_alerts = PredictiveOperationsService::get_sla_risk_alerts(pool).await.unwrap_or_default();
            for alert in &sla_alerts {
                if &alert.incident_id == inc_id && alert.risk_level == "HIGH" {
                    attention_items.push(DecisionAttentionItem {
                        item_id: format!("att-sla-{}", inc_id),
                        incident_id: inc_id.clone(),
                        category: "SLA_RISK".to_string(),
                        severity: "CRITICAL".to_string(),
                        description: format!(
                            "{}: SLA HIGH risk — {} min elapsed of {} min target.",
                            inc_id, alert.elapsed_minutes, alert.sla_target_minutes
                        ),
                        recommended_action: "SUPERVISOR_REVIEW or REASSIGN".to_string(),
                        policy_constraint: Some("POL-SLA-DISPATCH-01".to_string()),
                    });
                }
            }
        }

        // Workload alerts
        let workload = Self::build_workload_snapshot(pool).await;
        for overloaded in &workload.overloaded_technicians {
            attention_items.push(DecisionAttentionItem {
                item_id: format!("att-wl-{}", overloaded),
                incident_id: String::new(),
                category: "OVERLOADED_TEAM".to_string(),
                severity: "HIGH".to_string(),
                description: format!("Technician {} is overloaded. Workload redistribution may be required.", overloaded),
                recommended_action: "REDISTRIBUTE or ESCALATE".to_string(),
                policy_constraint: Some("POL-WORKLOAD-01".to_string()),
            });
        }

        // Dependency alerts across open incidents
        let mut all_deps: Vec<DependencyAlert> = Vec::new();
        for (inc_id, _, asset) in &open_incidents {
            let deps = Self::detect_dependencies(pool, inc_id, asset).await;
            all_deps.extend(deps);
        }

        // Routing recommendations
        let routing_recs = Self::list_routing_recommendations(pool).await.unwrap_or_default();
        let sla_recs = Self::list_sla_dispatch_recommendations(pool).await.unwrap_or_default();

        // Decision quality metrics
        let total_feedback: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM decision_feedback"
        )
        .fetch_one(pool)
        .await
        .unwrap_or(0);

        let accepted: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM decision_feedback WHERE human_decision = 'ACCEPTED'"
        )
        .fetch_one(pool)
        .await
        .unwrap_or(0);

        let modified: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM decision_feedback WHERE human_decision = 'MODIFIED'"
        )
        .fetch_one(pool)
        .await
        .unwrap_or(0);

        let rejected: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM decision_feedback WHERE human_decision = 'REJECTED'"
        )
        .fetch_one(pool)
        .await
        .unwrap_or(0);

        let (accept_rate, modify_rate, reject_rate) = if total_feedback > 0 {
            let t = total_feedback as f64;
            (accepted as f64 / t, modified as f64 / t, rejected as f64 / t)
        } else {
            (0.0, 0.0, 0.0)
        };

        let evaluation = DecisionQualityMetrics {
            routing_recommendation_acceptance_rate: accept_rate,
            human_modification_rate: modify_rate,
            recommendation_rejection_rate: reject_rate,
            sla_outcome_success_rate: 0.0, // requires outcome data over time
            duplicate_dispatch_prevention_count: 0,
            average_decision_latency_ms: 0.0,
            baseline_note: if total_feedback == 0 {
                "Insufficient feedback data to compute metrics. Baseline will be established after first human decisions are recorded.".to_string()
            } else {
                format!("Metrics computed from {} decision feedback records.", total_feedback)
            },
            verification_status: if total_feedback >= 10 {
                "EMPIRICALLY_EVALUATED".to_string()
            } else {
                "INSUFFICIENT_SAMPLE".to_string()
            },
        };

        Ok(DecisionIntelligenceOverview {
            decisions_requiring_attention: attention_items,
            routing_recommendations: routing_recs,
            sla_dispatch_recommendations: sla_recs,
            workload_snapshot: workload,
            dependency_alerts: all_deps,
            evaluation,
        })
    }

    // -----------------------------------------------------------------------
    // Decision Feedback
    // -----------------------------------------------------------------------

    pub async fn list_decision_feedback(
        pool: &DbPool,
    ) -> Result<Vec<DecisionFeedback>, AppError> {
        let rows = sqlx::query_as::<_, (String, String, String, String, String, String, Option<String>, Option<String>, Option<f64>, Option<i64>, String, String)>(
            "SELECT id, incident_id, recommendation_id, recommendation_type, recommended_action, human_decision, human_modified_to, outcome, resolution_minutes, sla_met, recorded_by, created_at FROM decision_feedback ORDER BY created_at DESC LIMIT 50"
        )
        .fetch_all(pool)
        .await
        .unwrap_or_default();

        Ok(rows.into_iter().map(|r| DecisionFeedback {
            feedback_id: r.0,
            incident_id: r.1,
            recommendation_id: r.2,
            recommendation_type: r.3,
            recommended_action: r.4,
            human_decision: r.5,
            human_modified_to: r.6,
            outcome: r.7,
            resolution_minutes: r.8,
            sla_met: r.9.map(|v| v == 1),
            recorded_by: r.10,
            created_at: r.11,
        }).collect())
    }

    // -----------------------------------------------------------------------
    // Internal helpers
    // -----------------------------------------------------------------------

    async fn build_workload_snapshot(pool: &DbPool) -> WorkloadSnapshot {
        let now = Utc::now().to_rfc3339();

        let technicians: Vec<(String, String, String, String)> = sqlx::query_as(
            "SELECT id, name, team, role FROM users WHERE is_active = 1 AND role IN ('TECHNICIAN', 'SUPERVISOR', 'FIELD_ENGINEER') ORDER BY name"
        )
        .fetch_all(pool)
        .await
        .unwrap_or_default();

        let mut loads: Vec<TechnicianLoad> = Vec::new();
        let mut overloaded: Vec<String> = Vec::new();
        let mut available: Vec<String> = Vec::new();
        let mut total_active = 0usize;
        let mut total_overdue = 0usize;

        for (tid, name, team, role) in &technicians {
            let active: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM tasks WHERE assigned_to = ? AND status NOT IN ('completed', 'verified')"
            )
            .bind(tid)
            .fetch_one(pool)
            .await
            .unwrap_or(0);

            let overdue: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM tasks WHERE assigned_to = ? AND status = 'overdue'"
            )
            .bind(tid)
            .fetch_one(pool)
            .await
            .unwrap_or(0);

            let capacity = if active >= 5 {
                overloaded.push(name.clone());
                "OVERLOADED"
            } else if active == 0 {
                available.push(name.clone());
                "AVAILABLE"
            } else {
                "MODERATE"
            };

            total_active += active as usize;
            total_overdue += overdue as usize;

            loads.push(TechnicianLoad {
                technician_id: tid.clone(),
                name: name.clone(),
                team: team.clone(),
                role: role.clone(),
                active_tasks: active as usize,
                overdue_tasks: overdue as usize,
                sla_at_risk_tasks: 0,
                estimated_capacity: capacity.to_string(),
                skills: vec![],
                location_scope: "Main Campus".to_string(),
            });
        }

        let pending_approvals: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM tasks WHERE status = 'pending_approval'"
        )
        .fetch_one(pool)
        .await
        .unwrap_or(0);

        WorkloadSnapshot {
            snapshot_id: format!("wls-{}", Uuid::new_v4()),
            snapshot_at: now,
            total_active_tasks: total_active,
            total_pending_approvals: pending_approvals as usize,
            total_overdue_tasks: total_overdue,
            technician_loads: loads,
            sla_risk_concentration: if total_overdue > 3 { "HIGH" } else if total_overdue > 0 { "MEDIUM" } else { "LOW" }.to_string(),
            overloaded_technicians: overloaded,
            available_technicians: available,
        }
    }

    async fn detect_dependencies(
        pool: &DbPool,
        incident_id: &str,
        asset_id: &Option<String>,
    ) -> Vec<DependencyAlert> {
        let now = Utc::now().to_rfc3339();
        let mut alerts: Vec<DependencyAlert> = Vec::new();

        // Check: related incident open on same asset
        if let Some(asset) = asset_id {
            let related: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM incidents WHERE asset_id = ? AND id != ? AND status NOT IN ('resolved', 'closed')"
            )
            .bind(asset)
            .bind(incident_id)
            .fetch_one(pool)
            .await
            .unwrap_or(0);

            if related > 0 {
                alerts.push(DependencyAlert {
                    alert_id: format!("dep-rel-{}", Uuid::new_v4()),
                    blocker_type: "RELATED_INCIDENT_OPEN".to_string(),
                    description: format!("{} other open incident(s) on asset {}. Review before dispatching to avoid duplicate work.", related, asset),
                    blocking_entity_id: Some(asset.clone()),
                    blocking_entity_type: Some("ASSET".to_string()),
                    severity: "INFORMATIONAL".to_string(),
                    detected_at: now.clone(),
                });
            }
        }

        // Check: pending approval on this incident
        let pending_approval: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM tasks WHERE incident_id = ? AND status = 'pending_approval'"
        )
        .bind(incident_id)
        .fetch_one(pool)
        .await
        .unwrap_or(0);

        if pending_approval > 0 {
            alerts.push(DependencyAlert {
                alert_id: format!("dep-appr-{}", Uuid::new_v4()),
                blocker_type: "APPROVAL_PENDING".to_string(),
                description: format!("Incident {} has a task pending approval. Execution cannot begin until approved.", incident_id),
                blocking_entity_id: Some(incident_id.to_string()),
                blocking_entity_type: Some("INCIDENT".to_string()),
                severity: "BLOCKING".to_string(),
                detected_at: now,
            });
        }

        alerts
    }

    fn select_best_assignee(
        ctx: &DecisionContext,
    ) -> (Option<String>, Option<String>, Option<String>, Vec<String>, Vec<RoutingAlternative>) {
        let loads = &ctx.team_workload_snapshot.technician_loads;

        // Find technician with lowest active task count (proxy for availability)
        let best = loads.iter()
            .filter(|t| t.estimated_capacity != "OVERLOADED")
            .min_by_key(|t| t.active_tasks);

        let (recommended_id, recommended_name, recommended_team, mut why) = match best {
            Some(tech) => {
                let mut reasons = vec![
                    format!("Capacity: {} active tasks ({})", tech.active_tasks, tech.estimated_capacity),
                    format!("Team: {}", tech.team),
                ];
                if let Some(hist) = ctx.historical_resolution_minutes {
                    reasons.push(format!("Historical resolution time on similar assets: {:.0} min", hist));
                }
                if ctx.sla_remaining_minutes.is_some() {
                    reasons.push(format!("SLA remaining: {} min", ctx.sla_remaining_minutes.unwrap_or(0)));
                }
                (
                    Some(tech.technician_id.clone()),
                    Some(tech.name.clone()),
                    Some(tech.team.clone()),
                    reasons,
                )
            }
            None => {
                (
                    None,
                    None,
                    Some("HVAC Team Queue".to_string()),
                    vec!["All technicians at capacity — team queue recommended".to_string()],
                )
            }
        };

        if ctx.asset_recurrence_count > 0 {
            why.push(format!(
                "Asset has {} prior incidents — familiarity with asset preferred.",
                ctx.asset_recurrence_count
            ));
        }
        if !ctx.dependency_alerts.is_empty() {
            why.push(format!(
                "{} operational dependency alert(s) detected — review before dispatch.",
                ctx.dependency_alerts.len()
            ));
        }

        let alternatives: Vec<RoutingAlternative> = loads.iter()
            .filter(|t| Some(&t.name) != recommended_name.as_ref())
            .take(2)
            .map(|t| RoutingAlternative {
                assignee_id: Some(t.technician_id.clone()),
                assignee_name: Some(t.name.clone()),
                team: Some(t.team.clone()),
                rationale: format!("{} active tasks — {}", t.active_tasks, t.estimated_capacity),
                trade_off: if t.active_tasks > 3 {
                    "Higher workload — may impact response time.".to_string()
                } else {
                    "Similar capacity to primary recommendation.".to_string()
                },
            })
            .collect();

        (recommended_id, recommended_name, recommended_team, why, alternatives)
    }
}
