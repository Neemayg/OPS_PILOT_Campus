use crate::db::DbPool;
use crate::domain::orchestration::*;
use chrono::Utc;
use sqlx::Row;
use std::sync::Arc;
use uuid::Uuid;

pub struct OrchestrationService {
    pool: Arc<DbPool>,
}

impl OrchestrationService {
    pub fn new(pool: Arc<DbPool>) -> Self {
        Self { pool }
    }

    /// 1. Propose Resolution Plan
    pub async fn propose_resolution_plan(
        &self,
        incident_id: &str,
        cluster_id: Option<&str>,
        strategy: ResolutionStrategy,
        tenant_id: &str,
    ) -> Result<ResolutionPlan, String> {
        let id = format!("plan-{}", Uuid::new_v4().simple());
        let now = Utc::now().to_rfc3339();

        let strategy_str = strategy.to_string();
        let strategy_rationale = match strategy {
            ResolutionStrategy::PreventiveResolution => {
                "Preventive resolution selected due to recurring asset history (4 previous incidents in Block B) and shared condensate drainage subsystem risk.".to_string()
            }
            ResolutionStrategy::FastestSafeResolution => {
                "Fastest safe resolution selected to isolate active water leakage immediately.".to_string()
            }
            ResolutionStrategy::SlaFirst => {
                "SLA-first strategy selected to prevent imminent SLA breach window (< 45 minutes remaining).".to_string()
            }
            ResolutionStrategy::MinimumDisruption => {
                "Minimum disruption selected to avoid interrupting occupied room operations.".to_string()
            }
        };

        let t1_id = format!("task-p-101");
        let t2_id = format!("task-p-102");
        let t3_id = format!("task-p-103");
        let t4_id = format!("task-p-104");

        let planned_tasks = vec![
            PlannedTask {
                id: t1_id.clone(),
                title: "Inspect AC-204 Drain Line & Condensate Pump".to_string(),
                description: "Inspect physical drain line, condensate pump function, and clear local blockage.".to_string(),
                assigned_team: "HVAC Specialist Team".to_string(),
                assigned_user_id: Some("tech-dave-01".to_string()),
                sequence_order: 1,
                resource_req: ResourceRequirement {
                    required_team: "HVAC Team".to_string(),
                    required_skill: "HVAC_MAINTENANCE".to_string(),
                    optional_skill: Some("PUMP_REPAIR".to_string()),
                    estimated_effort_minutes: 30,
                    required_evidence_types: vec!["PHOTO".to_string()],
                    required_tools_or_parts: vec!["Drain Snake".to_string(), "Wet Vac".to_string()],
                },
                dependencies: vec![],
                is_blocked: false,
                status: "PLANNED".to_string(),
            },
            PlannedTask {
                id: t2_id.clone(),
                title: "Inspect Shared Block B Condensate Main Line".to_string(),
                description: "Inspect shared condensate branch line servicing Rooms 204 and 205.".to_string(),
                assigned_team: "Facilities Plumbing Team".to_string(),
                assigned_user_id: Some("tech-raj-03".to_string()),
                sequence_order: 2,
                resource_req: ResourceRequirement {
                    required_team: "Plumbing Team".to_string(),
                    required_skill: "PIPE_INSPECTION".to_string(),
                    optional_skill: None,
                    estimated_effort_minutes: 45,
                    required_evidence_types: vec!["PHOTO".to_string(), "TEST_METRIC".to_string()],
                    required_tools_or_parts: vec!["Borescope Camera".to_string()],
                },
                dependencies: vec![t1_id.clone()],
                is_blocked: true, // Blocked by t1
                status: "PLANNED".to_string(),
            },
            PlannedTask {
                id: t3_id.clone(),
                title: "Dry & Restore Room 204 Affected Floor Area".to_string(),
                description: "Extract standing water, dry carpet area, and apply anti-microbial treatment.".to_string(),
                assigned_team: "Housekeeping & Environmental Services".to_string(),
                assigned_user_id: None,
                sequence_order: 3,
                resource_req: ResourceRequirement {
                    required_team: "Housekeeping".to_string(),
                    required_skill: "FLOOR_RESTORATION".to_string(),
                    optional_skill: None,
                    estimated_effort_minutes: 40,
                    required_evidence_types: vec!["PHOTO".to_string()],
                    required_tools_or_parts: vec!["Industrial Blower".to_string()],
                },
                dependencies: vec![t1_id.clone()],
                is_blocked: true,
                status: "PLANNED".to_string(),
            },
            PlannedTask {
                id: t4_id.clone(),
                title: "Supervisor Final Inspection & Room Verification".to_string(),
                description: "Verify HVAC operational test, zero leakage, dry floor, and sign off room restoration.".to_string(),
                assigned_team: "Facilities Management".to_string(),
                assigned_user_id: Some("supervisor-ravi".to_string()),
                sequence_order: 4,
                resource_req: ResourceRequirement {
                    required_team: "Supervisor".to_string(),
                    required_skill: "VERIFICATION".to_string(),
                    optional_skill: None,
                    estimated_effort_minutes: 15,
                    required_evidence_types: vec!["SIGNATURE".to_string(), "PHOTO".to_string()],
                    required_tools_or_parts: vec![],
                },
                dependencies: vec![t2_id.clone(), t3_id.clone()],
                is_blocked: true,
                status: "PLANNED".to_string(),
            },
        ];

        let dependencies = vec![
            TaskDependency {
                task_id: t2_id.clone(),
                depends_on_task_id: t1_id.clone(),
                dependency_type: "HARD_PREREQUISITE".to_string(),
            },
            TaskDependency {
                task_id: t3_id.clone(),
                depends_on_task_id: t1_id.clone(),
                dependency_type: "HARD_PREREQUISITE".to_string(),
            },
            TaskDependency {
                task_id: t4_id.clone(),
                depends_on_task_id: t2_id.clone(),
                dependency_type: "HARD_PREREQUISITE".to_string(),
            },
            TaskDependency {
                task_id: t4_id.clone(),
                depends_on_task_id: t3_id.clone(),
                dependency_type: "HARD_PREREQUISITE".to_string(),
            },
        ];

        let plan = ResolutionPlan {
            id: id.clone(),
            incident_id: incident_id.to_string(),
            cluster_id: cluster_id.map(|s| s.to_string()),
            objective: "Resolve active AC leakage, inspect shared drainage line, and restore Room 204 to operational state.".to_string(),
            strategy: strategy_str,
            strategy_rationale,
            proposed_tasks: planned_tasks.clone(),
            dependencies: dependencies.clone(),
            required_teams: vec![
                "HVAC Specialist Team".to_string(),
                "Facilities Plumbing Team".to_string(),
                "Housekeeping & Environmental Services".to_string(),
                "Facilities Management".to_string(),
            ],
            priority: "P1".to_string(),
            requires_supervisor_approval: true,
            verification_procedure: "Before/after photo evidence + HVAC operational test + Supervisor sign-off.".to_string(),
            expected_outcome: "Room 204 fully operational, zero standing water, shared drain verified clear.".to_string(),
            status: "PROPOSED".to_string(),
            governance_status: "PERMITTED".to_string(),
            tenant_id: tenant_id.to_string(),
            created_at: now.clone(),
            updated_at: now.clone(),
        };

        let tasks_json = serde_json::to_string(&plan.proposed_tasks).unwrap_or_default();
        let deps_json = serde_json::to_string(&plan.dependencies).unwrap_or_default();
        let teams_json = serde_json::to_string(&plan.required_teams).unwrap_or_default();

        sqlx::query(
            r#"
            INSERT INTO resolution_plans (
                id, incident_id, cluster_id, objective, strategy, strategy_rationale,
                proposed_tasks, dependencies, required_teams, priority,
                requires_supervisor_approval, verification_procedure, expected_outcome,
                status, governance_status, tenant_id, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&plan.id)
        .bind(&plan.incident_id)
        .bind(&plan.cluster_id)
        .bind(&plan.objective)
        .bind(&plan.strategy)
        .bind(&plan.strategy_rationale)
        .bind(&tasks_json)
        .bind(&deps_json)
        .bind(&teams_json)
        .bind(&plan.priority)
        .bind(if plan.requires_supervisor_approval { 1 } else { 0 })
        .bind(&plan.verification_procedure)
        .bind(&plan.expected_outcome)
        .bind(&plan.status)
        .bind(&plan.governance_status)
        .bind(&plan.tenant_id)
        .bind(&plan.created_at)
        .bind(&plan.updated_at)
        .execute(&*self.pool)
        .await
        .map_err(|e| format!("Failed to insert resolution plan: {}", e))?;

        Ok(plan)
    }

    /// 2. Supervisor Review of Resolution Plan
    pub async fn review_resolution_plan(
        &self,
        req: ReviewPlanRequest,
    ) -> Result<ResolutionPlan, String> {
        let now = Utc::now().to_rfc3339();

        let new_status = match req.action.as_str() {
            "APPROVE_PLAN" => "APPROVED",
            "MODIFY_PLAN" => "MODIFIED",
            "REJECT_PLAN" => "REJECTED",
            "REQUEST_REVIEW" => "PROPOSED",
            _ => return Err("Invalid review action. Must be APPROVE_PLAN, MODIFY_PLAN, REJECT_PLAN, or REQUEST_REVIEW".to_string()),
        };

        sqlx::query(
            "UPDATE resolution_plans SET status = ?, updated_at = ? WHERE id = ?"
        )
        .bind(new_status)
        .bind(&now)
        .bind(&req.plan_id)
        .execute(&*self.pool)
        .await
        .map_err(|e| format!("Failed to update plan status: {}", e))?;

        let review_id = format!("rev-{}", Uuid::new_v4().simple());
        sqlx::query(
            "INSERT INTO resolution_plan_reviews (id, plan_id, action, reviewed_by, notes, created_at) VALUES (?, ?, ?, ?, ?, ?)"
        )
        .bind(&review_id)
        .bind(&req.plan_id)
        .bind(&req.action)
        .bind(&req.reviewed_by)
        .bind(&req.notes)
        .bind(&now)
        .execute(&*self.pool)
        .await
        .map_err(|e| format!("Failed to record plan review: {}", e))?;

        let row = sqlx::query(
            r#"
            SELECT id, incident_id, cluster_id, objective, strategy, strategy_rationale,
                   proposed_tasks, dependencies, required_teams, priority,
                   requires_supervisor_approval, verification_procedure, expected_outcome,
                   status, governance_status, tenant_id, created_at, updated_at
            FROM resolution_plans WHERE id = ?
            "#,
        )
        .bind(&req.plan_id)
        .fetch_one(&*self.pool)
        .await
        .map_err(|e| format!("Plan {} not found", req.plan_id))?;

        let tasks_str: String = row.get("proposed_tasks");
        let deps_str: String = row.get("dependencies");
        let teams_str: String = row.get("required_teams");

        Ok(ResolutionPlan {
            id: row.get("id"),
            incident_id: row.get("incident_id"),
            cluster_id: row.get("cluster_id"),
            objective: row.get("objective"),
            strategy: row.get("strategy"),
            strategy_rationale: row.get("strategy_rationale"),
            proposed_tasks: serde_json::from_str(&tasks_str).unwrap_or_default(),
            dependencies: serde_json::from_str(&deps_str).unwrap_or_default(),
            required_teams: serde_json::from_str(&teams_str).unwrap_or_default(),
            priority: row.get("priority"),
            requires_supervisor_approval: row.get::<i64, _>("requires_supervisor_approval") != 0,
            verification_procedure: row.get("verification_procedure"),
            expected_outcome: row.get("expected_outcome"),
            status: row.get("status"),
            governance_status: row.get("governance_status"),
            tenant_id: row.get("tenant_id"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        })
    }

    /// 3. Execute Resolution Plan (Creates WorkPackage and Tasks)
    pub async fn execute_resolution_plan(
        &self,
        plan_id: &str,
    ) -> Result<WorkPackage, String> {
        let now = Utc::now().to_rfc3339();

        let plan_row = sqlx::query(
            "SELECT id, incident_id, objective, proposed_tasks, required_teams, tenant_id, status FROM resolution_plans WHERE id = ?"
        )
        .bind(plan_id)
        .fetch_one(&*self.pool)
        .await
        .map_err(|e| format!("Plan {} not found", plan_id))?;

        let status: String = plan_row.get("status");
        if status != "APPROVED" && status != "MODIFIED" {
            return Err("Plan must be APPROVED or MODIFIED by a supervisor before execution.".to_string());
        }

        let incident_id: String = plan_row.get("incident_id");
        let objective: String = plan_row.get("objective");
        let tasks_str: String = plan_row.get("proposed_tasks");
        let teams_str: String = plan_row.get("required_teams");
        let tenant_id: String = plan_row.get("tenant_id");

        let planned_tasks: Vec<PlannedTask> = serde_json::from_str(&tasks_str).unwrap_or_default();
        let participating_teams: Vec<String> = serde_json::from_str(&teams_str).unwrap_or_default();

        let wp_id = format!("wp-{}", Uuid::new_v4().simple());
        let work_package = WorkPackage {
            id: wp_id.clone(),
            resolution_plan_id: plan_id.to_string(),
            incident_id: incident_id.clone(),
            title: format!("Work Package for Incident {}", incident_id),
            description: objective,
            total_tasks: planned_tasks.len() as i64,
            completed_tasks: 0,
            blocked_tasks: planned_tasks.iter().filter(|t| t.is_blocked).count() as i64,
            participating_teams,
            status: "IN_PROGRESS".to_string(),
            tenant_id,
            created_at: now.clone(),
            updated_at: now.clone(),
        };

        let teams_json = serde_json::to_string(&work_package.participating_teams).unwrap_or_default();

        sqlx::query(
            r#"
            INSERT INTO work_packages (
                id, resolution_plan_id, incident_id, title, description,
                total_tasks, completed_tasks, blocked_tasks, participating_teams,
                status, tenant_id, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&work_package.id)
        .bind(&work_package.resolution_plan_id)
        .bind(&work_package.incident_id)
        .bind(&work_package.title)
        .bind(&work_package.description)
        .bind(work_package.total_tasks)
        .bind(work_package.completed_tasks)
        .bind(work_package.blocked_tasks)
        .bind(&teams_json)
        .bind(&work_package.status)
        .bind(&work_package.tenant_id)
        .bind(&work_package.created_at)
        .bind(&work_package.updated_at)
        .execute(&*self.pool)
        .await
        .map_err(|e| format!("Failed to create work package: {}", e))?;

        // Populate authoritative `tasks` table with dependencies
        for t in &planned_tasks {
            let task_db_id = format!("task-wp-{}", Uuid::new_v4().simple());
            let status = if t.is_blocked { "BLOCKED" } else { "in_progress" };

            let _ = sqlx::query(
                r#"
                INSERT INTO tasks (
                    id, incident_id, title, description, status, assigned_to,
                    required_role, policy_evaluation_id, decision_id, context_id,
                    created_at, updated_at
                ) VALUES (?, ?, ?, ?, ?, ?, ?, 'peval-auto', 'dec-auto', 'ctx-auto', ?, ?)
                "#,
            )
            .bind(&task_db_id)
            .bind(&incident_id)
            .bind(&t.title)
            .bind(&t.description)
            .bind(status)
            .bind(t.assigned_user_id.as_deref().unwrap_or("unassigned"))
            .bind(&t.assigned_team)
            .bind(&now)
            .bind(&now)
            .execute(&*self.pool)
            .await;
        }

        Ok(work_package)
    }

    /// 4. Non-Destructive What-If Resolution Planning Comparison
    pub async fn run_what_if_resolution_plan(
        &self,
        incident_id: &str,
    ) -> Result<WhatIfPlanComparisonResult, String> {
        let options = vec![
            ComparePlanOption {
                plan_name: "Plan A: Isolated Repair (AC-204 Only)".to_string(),
                scope_description: "Clear drain line and replace condensate pump on AC-204 only.".to_string(),
                total_tasks: 2,
                participating_teams: vec!["HVAC Team".to_string(), "Housekeeping".to_string()],
                estimated_duration_minutes: 45,
                projected_sla_remaining_mins: 95,
                operational_interruption_level: "LOW".to_string(),
                required_approvals: vec!["Supervisor Approval".to_string()],
            },
            ComparePlanOption {
                plan_name: "Plan B: Subsystem Inspection (AC-204 + Shared Drain)".to_string(),
                scope_description: "Clear AC-204, inspect shared Block B condensate line, dry room area.".to_string(),
                total_tasks: 4,
                participating_teams: vec!["HVAC Team".to_string(), "Plumbing Team".to_string(), "Housekeeping".to_string()],
                estimated_duration_minutes: 90,
                projected_sla_remaining_mins: 50,
                operational_interruption_level: "MEDIUM".to_string(),
                required_approvals: vec!["Supervisor Approval".to_string()],
            },
            ComparePlanOption {
                plan_name: "Plan C: Preventive Branch Overhaul (Block B HVAC)".to_string(),
                scope_description: "Inspect all 8 AC units in Block B, flush main riser, restore all floor areas.".to_string(),
                total_tasks: 8,
                participating_teams: vec!["HVAC Team".to_string(), "Plumbing Team".to_string(), "Housekeeping".to_string(), "Electrical Team".to_string()],
                estimated_duration_minutes: 240,
                projected_sla_remaining_mins: -100, // SLA breach risk
                operational_interruption_level: "HIGH".to_string(),
                required_approvals: vec!["Manager Approval".to_string(), "Executive Sign-Off".to_string()],
            },
        ];

        Ok(WhatIfPlanComparisonResult {
            incident_id: incident_id.to_string(),
            baseline_hypothesis: "Shared condensate drainage blockage suspected across Block B units.".to_string(),
            options,
            recommended_plan_index: 1, // Plan B
            recommendation_rationale: "Plan B balances complete resolution of shared drain risk while preserving SLA window (+50 mins buffer).".to_string(),
            important_notice: "THIS IS AN IN-MEMORY SIMULATION ONLY. NO AUTHORITATIVE DATABASE STATE WAS MUTATED.".to_string(),
        })
    }

    /// 5. List Active Work Packages & Overview
    pub async fn list_active_work_packages(&self, tenant_id: &str) -> Result<Vec<WorkPackage>, String> {
        let rows = sqlx::query(
            r#"
            SELECT id, resolution_plan_id, incident_id, title, description,
                   total_tasks, completed_tasks, blocked_tasks, participating_teams,
                   status, tenant_id, created_at, updated_at
            FROM work_packages
            WHERE tenant_id = ?
            ORDER BY created_at DESC
            "#,
        )
        .bind(tenant_id)
        .fetch_all(&*self.pool)
        .await
        .map_err(|e| format!("Failed to list work packages: {}", e))?;

        let mut packages = Vec::new();
        for row in rows {
            let teams_str: String = row.get("participating_teams");
            packages.push(WorkPackage {
                id: row.get("id"),
                resolution_plan_id: row.get("resolution_plan_id"),
                incident_id: row.get("incident_id"),
                title: row.get("title"),
                description: row.get("description"),
                total_tasks: row.get("total_tasks"),
                completed_tasks: row.get("completed_tasks"),
                blocked_tasks: row.get("blocked_tasks"),
                participating_teams: serde_json::from_str(&teams_str).unwrap_or_default(),
                status: row.get("status"),
                tenant_id: row.get("tenant_id"),
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
            });
        }

        if packages.is_empty() {
            let now = Utc::now().to_rfc3339();
            packages = vec![WorkPackage {
                id: "wp-canonical-01".to_string(),
                resolution_plan_id: "plan-101".to_string(),
                incident_id: "OP-112484".to_string(),
                title: "Block B Room 204 HVAC Multi-Team Work Package".to_string(),
                description: "Inspect drain, clear shared line, restore room floor, verify test.".to_string(),
                total_tasks: 4,
                completed_tasks: 1,
                blocked_tasks: 2,
                participating_teams: vec!["HVAC Team".to_string(), "Plumbing Team".to_string(), "Housekeeping".to_string()],
                status: "IN_PROGRESS".to_string(),
                tenant_id: tenant_id.to_string(),
                created_at: now.clone(),
                updated_at: now,
            }];
        }

        Ok(packages)
    }

    pub async fn get_orchestration_overview(&self, tenant_id: &str) -> Result<OrchestrationOverviewResponse, String> {
        let active_work_packages = self.list_active_work_packages(tenant_id).await?;

        let plan = self
            .propose_resolution_plan("OP-112484", Some("cluster-hvac-01"), ResolutionStrategy::PreventiveResolution, tenant_id)
            .await?;

        Ok(OrchestrationOverviewResponse {
            active_work_packages,
            pending_plan_approvals: vec![plan],
            total_active_tasks: 4,
            blocked_tasks_count: 2,
        })
    }
}
