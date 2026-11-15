use crate::audit::log_audit_event_tx;
use crate::db::DbPool;
use crate::domain::context::IncidentContextRow;
use crate::domain::decision::IncidentDecisionRow;
use crate::domain::incident::Incident;
use crate::domain::policy::{ActorAuthority, IncidentPolicyEvaluationRow};
use crate::domain::task::{
    ApproveTaskRequest, AssignTaskRequest, CreateTaskRequest, TaskApprovalResponse,
    TaskApprovalRow, TaskNotificationResponse, TaskNotificationRow, TaskResponse, TaskRow,
    TaskStatus,
};
use crate::domain::understanding::IncidentUnderstandingRow;
use crate::errors::AppError;
use chrono::Utc;
use serde_json::json;
use tracing::info;

#[derive(Debug, Clone)]
pub struct Technician {
    pub id: String,
    pub name: String,
    pub role: String,
    pub team: String,
    pub skills: Vec<String>,
    pub is_active: bool,
    pub active_task_count: usize,
}

pub fn get_technician_roster() -> Vec<Technician> {
    vec![
        Technician {
            id: "tech-hvac-01".to_string(),
            name: "Dave Miller".to_string(),
            role: "HVAC_TECHNICIAN".to_string(),
            team: "HVAC".to_string(),
            skills: vec!["HVAC".to_string(), "Chillers".to_string(), "AC".to_string()],
            is_active: true,
            active_task_count: 1,
        },
        Technician {
            id: "technician-dave".to_string(),
            name: "Dave Miller".to_string(),
            role: "HVAC_TECHNICIAN".to_string(),
            team: "HVAC Team".to_string(),
            skills: vec!["HVAC".to_string(), "Chillers".to_string(), "AC".to_string()],
            is_active: true,
            active_task_count: 0,
        },
        Technician {
            id: "tech-elec-01".to_string(),
            name: "Sarah Jenkins".to_string(),
            role: "ELECTRICAL_TECHNICIAN".to_string(),
            team: "Electrical".to_string(),
            skills: vec![
                "Electrical".to_string(),
                "High Voltage".to_string(),
                "Power".to_string(),
            ],
            is_active: true,
            active_task_count: 0,
        },
        Technician {
            id: "tech-plumb-01".to_string(),
            name: "Carlos Ruiz".to_string(),
            role: "PLUMBING_TECHNICIAN".to_string(),
            team: "Plumbing".to_string(),
            skills: vec![
                "Plumbing".to_string(),
                "Pipes".to_string(),
                "Water".to_string(),
            ],
            is_active: true,
            active_task_count: 0,
        },
        Technician {
            id: "tech-avit-01".to_string(),
            name: "Alex Chen".to_string(),
            role: "AV_IT_TECHNICIAN".to_string(),
            team: "AV_IT".to_string(),
            skills: vec!["AV".to_string(), "IT".to_string(), "Projectors".to_string()],
            is_active: true,
            active_task_count: 2,
        },
        Technician {
            id: "tech-gen-01".to_string(),
            name: "Sam Taylor".to_string(),
            role: "FACILITIES_TECHNICIAN".to_string(),
            team: "General_Facilities".to_string(),
            skills: vec!["General Maintenance".to_string()],
            is_active: true,
            active_task_count: 0,
        },
        Technician {
            id: "tech-inactive-01".to_string(),
            name: "Bob Slack".to_string(),
            role: "HVAC_TECHNICIAN".to_string(),
            team: "HVAC".to_string(),
            skills: vec!["HVAC".to_string()],
            is_active: false,
            active_task_count: 0,
        },
    ]
}

pub struct TaskWorkflowService;

impl TaskWorkflowService {
    pub async fn create_task_for_incident(
        pool: &DbPool,
        incident_id: &str,
        req: CreateTaskRequest,
        actor_id: &str,
        actor_authority: &str,
    ) -> Result<TaskResponse, AppError> {
        // 1. Verify Incident exists
        let _incident = sqlx::query_as::<_, Incident>("SELECT id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at FROM incidents WHERE id = ?")
            .bind(incident_id)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("PREREQUISITE_MISSING: Incident {} not found", incident_id)))?;

        // 2. Verify Understanding exists
        let understanding = sqlx::query_as::<_, IncidentUnderstandingRow>(
            "SELECT * FROM incident_understandings WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
        )
        .bind(incident_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| {
            AppError::UnprocessableEntity(format!("PREREQUISITE_MISSING: Understanding not found for incident {}", incident_id))
        })?;

        // 3. Verify Context exists
        let context = sqlx::query_as::<_, IncidentContextRow>(
            "SELECT * FROM incident_contexts WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
        )
        .bind(incident_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| {
            AppError::UnprocessableEntity(format!("PREREQUISITE_MISSING: Context not found for incident {}", incident_id))
        })?;

        // 4. Verify Decision exists
        let decision = sqlx::query_as::<_, IncidentDecisionRow>(
            "SELECT * FROM incident_decisions WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
        )
        .bind(incident_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| {
            AppError::UnprocessableEntity(format!("PREREQUISITE_MISSING: Decision not found for incident {}", incident_id))
        })?;

        // 5. Verify Policy Evaluation exists
        let policy_eval = sqlx::query_as::<_, IncidentPolicyEvaluationRow>(
            "SELECT * FROM incident_policy_evaluations WHERE incident_id = ? ORDER BY created_at DESC LIMIT 1",
        )
        .bind(incident_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| {
            AppError::UnprocessableEntity(format!("PREREQUISITE_MISSING: Policy evaluation not found for incident {}", incident_id))
        })?;

        // 6. Check Policy Staleness
        if policy_eval.result == "POLICY_UNAVAILABLE" || policy_eval.result == "POLICY_CONFLICT" {
            return Err(AppError::UnprocessableEntity(format!(
                "POLICY_STALE: Policy evaluation state is {}",
                policy_eval.result
            )));
        }

        let permitted_actions: Vec<String> =
            serde_json::from_str(&policy_eval.permitted_actions).unwrap_or_default();
        if !permitted_actions.contains(&"CREATE_TASK".to_string())
            && policy_eval.result != "REQUIRES_APPROVAL"
        {
            return Err(AppError::Forbidden(format!(
                "ACTION_NOT_PERMITTED: Policy evaluation result '{}' does not permit CREATE_TASK",
                policy_eval.result
            )));
        }

        // Handle specific policy results
        let initial_status = match policy_eval.result.as_str() {
            "ALLOW" => TaskStatus::Open,
            "REQUIRES_APPROVAL" => TaskStatus::PendingApproval,
            "DENY" => {
                return Err(AppError::Forbidden(
                    "ACTION_NOT_PERMITTED: Policy explicitly DENIED task creation".to_string(),
                ));
            }
            "ESCALATE" => {
                return Err(AppError::Forbidden(
                    "ACTION_NOT_PERMITTED: Policy requires ESCALATION before task creation"
                        .to_string(),
                ));
            }
            "CLARIFICATION_REQUIRED" => {
                return Err(AppError::Forbidden(
                    "ACTION_NOT_PERMITTED: Policy requires CLARIFICATION before task creation"
                        .to_string(),
                ));
            }
            "POLICY_CONFLICT" => {
                return Err(AppError::UnprocessableEntity(
                    "POLICY_CONFLICT: Unresolved policy conflict prevents task creation"
                        .to_string(),
                ));
            }
            _ => {
                return Err(AppError::UnprocessableEntity(
                    "POLICY_UNAVAILABLE: Valid policy result required for task creation"
                        .to_string(),
                ));
            }
        };

        // 7. Check if task already exists (Idempotency check)
        let existing_task =
            sqlx::query_as::<_, TaskRow>("SELECT * FROM tasks WHERE incident_id = ?")
                .bind(incident_id)
                .fetch_optional(pool)
                .await?;

        if let Some(t) = existing_task {
            info!("Task already exists for incident {}: {}", incident_id, t.id);
            return Self::get_task_by_id(pool, &t.id).await;
        }

        // 8. Generate task details
        let task_id = format!(
            "TSK-{}",
            &uuid::Uuid::new_v4().to_string()[..8].to_uppercase()
        );
        let title = req
            .title
            .unwrap_or_else(|| format!("Operational Task for Incident {}", incident_id));
        let description = req.description.unwrap_or_else(|| {
            format!(
                "Summary: {}. Routing: {}. Priority: {}",
                understanding.summary, decision.recommended_routing, decision.recommended_priority
            )
        });
        let required_role = format!("{}_TECHNICIAN", decision.recommended_routing.to_uppercase());
        let now = Utc::now().to_rfc3339();

        // 9. Database transaction
        let mut tx = pool.begin().await?;

        sqlx::query(
            r#"
            INSERT INTO tasks (
                id, incident_id, policy_evaluation_id, decision_id, context_id,
                title, description, assigned_to, assigned_by, required_role,
                status, created_at, updated_at, started_at, completed_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&task_id)
        .bind(incident_id)
        .bind(&policy_eval.id)
        .bind(&decision.id)
        .bind(&context.id)
        .bind(&title)
        .bind(&description)
        .bind(None::<String>)
        .bind(None::<String>)
        .bind(&required_role)
        .bind(initial_status.as_str())
        .bind(&now)
        .bind(&now)
        .bind(None::<String>)
        .bind(None::<String>)
        .execute(&mut *tx)
        .await?;

        // 10. Audit event
        log_audit_event_tx(
            &mut *tx,
            "TASK_CREATED",
            "task",
            &task_id,
            actor_id,
            json!({
                "incident_id": incident_id,
                "policy_evaluation_id": policy_eval.id,
                "initial_status": initial_status.as_str(),
                "actor_authority": actor_authority
            }),
        )
        .await?;

        tx.commit().await?;

        Self::get_task_by_id(pool, &task_id).await
    }

    pub async fn approve_task(
        pool: &DbPool,
        task_id: &str,
        req: ApproveTaskRequest,
        actor_id: &str,
        actor_authority_str: &str,
    ) -> Result<TaskResponse, AppError> {
        let task = sqlx::query_as::<_, TaskRow>("SELECT * FROM tasks WHERE id = ?")
            .bind(task_id)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("TASK_NOT_FOUND: Task {} not found", task_id))
            })?;

        // Check current state
        if task.status != "pending_approval" {
            if task.status == "open" || task.status == "assigned" || task.status == "in_progress" {
                // Idempotent return if already approved
                return Self::get_task_by_id(pool, task_id).await;
            }
            return Err(AppError::Conflict(format!(
                "INVALID_TASK_STATE: Cannot approve task in status '{}'",
                task.status
            )));
        }

        // Check actor authority (Must be Supervisor or higher)
        let authority = ActorAuthority::from_str(actor_authority_str);
        if authority < ActorAuthority::Supervisor {
            return Err(AppError::Forbidden(format!(
                "UNAUTHORIZED_ACTOR: Actor {} with authority '{}' is not authorized to approve tasks. Requires Supervisor authority.",
                actor_id, actor_authority_str
            )));
        }

        // Verify policy evaluation is still valid
        let policy_eval = sqlx::query_as::<_, IncidentPolicyEvaluationRow>(
            "SELECT * FROM incident_policy_evaluations WHERE id = ?",
        )
        .bind(&task.policy_evaluation_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| {
            AppError::UnprocessableEntity(
                "POLICY_STALE: Linked policy evaluation not found".to_string(),
            )
        })?;

        if policy_eval.result == "DENY" || policy_eval.result == "POLICY_CONFLICT" {
            return Err(AppError::UnprocessableEntity(format!(
                "POLICY_STALE: Linked policy evaluation result is '{}'",
                policy_eval.result
            )));
        }

        let approval_id = format!(
            "APP-{}",
            &uuid::Uuid::new_v4().to_string()[..8].to_uppercase()
        );
        let now = Utc::now().to_rfc3339();

        let mut tx = pool.begin().await?;

        // 1. Insert approval record
        sqlx::query(
            r#"
            INSERT INTO task_approvals (
                id, task_id, incident_id, approver_id, approver_role,
                approval_status, comments, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&approval_id)
        .bind(task_id)
        .bind(&task.incident_id)
        .bind(actor_id)
        .bind(authority.to_string())
        .bind("APPROVED")
        .bind(req.comments.as_deref())
        .bind(&now)
        .execute(&mut *tx)
        .await?;

        // 2. Update task status to open
        sqlx::query("UPDATE tasks SET status = 'open', updated_at = ? WHERE id = ?")
            .bind(&now)
            .bind(task_id)
            .execute(&mut *tx)
            .await?;

        // 3. Audit event
        log_audit_event_tx(
            &mut *tx,
            "TASK_APPROVED",
            "task",
            task_id,
            actor_id,
            json!({
                "incident_id": task.incident_id,
                "approval_id": approval_id,
                "approver_role": authority.to_string(),
                "previous_status": "pending_approval",
                "new_status": "open"
            }),
        )
        .await?;

        tx.commit().await?;

        Self::get_task_by_id(pool, task_id).await
    }

    pub async fn assign_task(
        pool: &DbPool,
        task_id: &str,
        req: AssignTaskRequest,
        actor_id: &str,
        actor_authority_str: &str,
    ) -> Result<TaskResponse, AppError> {
        let task = sqlx::query_as::<_, TaskRow>("SELECT * FROM tasks WHERE id = ?")
            .bind(task_id)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("TASK_NOT_FOUND: Task {} not found", task_id))
            })?;

        if task.status == "pending_approval" {
            return Err(AppError::Conflict(
                "APPROVAL_REQUIRED: Task must be approved before assignment".to_string(),
            ));
        }

        if task.status == "awaiting_verification" || task.status == "completed" {
            return Err(AppError::Conflict(format!(
                "INVALID_TASK_STATE: Cannot assign task in terminal state '{}'",
                task.status
            )));
        }

        // Check policy evaluation permits ASSIGN_TASK
        let policy_eval = sqlx::query_as::<_, IncidentPolicyEvaluationRow>(
            "SELECT * FROM incident_policy_evaluations WHERE id = ?",
        )
        .bind(&task.policy_evaluation_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| {
            AppError::UnprocessableEntity(
                "POLICY_STALE: Linked policy evaluation not found".to_string(),
            )
        })?;

        let permitted: Vec<String> =
            serde_json::from_str(&policy_eval.permitted_actions).unwrap_or_default();
        if !permitted.contains(&"ASSIGN_TASK".to_string())
            && policy_eval.result != "ALLOW"
            && policy_eval.result != "REQUIRES_APPROVAL"
            && policy_eval.result != "ESCALATE"
        {
            return Err(AppError::Forbidden(
                "ACTION_NOT_PERMITTED: Policy evaluation does not permit ASSIGN_TASK".to_string(),
            ));
        }

        // Verify actor authority
        let authority = ActorAuthority::from_str(actor_authority_str);
        if authority < ActorAuthority::Supervisor && actor_id != "SYSTEM" {
            return Err(AppError::Forbidden(format!(
                "UNAUTHORIZED_ACTOR: Actor {} with authority '{}' is not authorized to assign tasks",
                actor_id, actor_authority_str
            )));
        }

        // Deterministic assignment selection
        let roster = get_technician_roster();
        let selected_tech = if let Some(target_id) = &req.assignee_id {
            // Static roster first, then real technician accounts from `users`
            // (e.g. technicians who signed in through role-PIN verification).
            let tech = match roster.iter().find(|t| &t.id == target_id) {
                Some(t) => t.clone(),
                None => {
                    let row: Option<(String, String, String, String, i64)> = sqlx::query_as(
                        "SELECT id, name, role, team, is_active FROM users WHERE id = ?",
                    )
                    .bind(target_id)
                    .fetch_optional(pool)
                    .await?;
                    match row {
                        Some((id, name, role, team, is_active))
                            if ActorAuthority::from_str(&role) == ActorAuthority::Technician =>
                        {
                            Technician {
                                id,
                                name,
                                role,
                                team,
                                skills: vec![],
                                is_active: is_active == 1,
                                active_task_count: 0,
                            }
                        }
                        _ => {
                            return Err(AppError::NotFound(format!(
                                "NO_ELIGIBLE_ASSIGNEE: Technician {} not found",
                                target_id
                            )))
                        }
                    }
                }
            };
            let tech = &tech;

            if !tech.is_active {
                return Err(AppError::UnprocessableEntity(format!(
                    "NO_ELIGIBLE_ASSIGNEE: Technician {} is inactive",
                    target_id
                )));
            }
            tech.clone()
        } else {
            // Find team matching task.required_role or decision routing
            let team_target = task
                .required_role
                .trim_end_matches("_TECHNICIAN")
                .to_uppercase();

            let eligible: Vec<&Technician> = roster
                .iter()
                .filter(|t| {
                    t.is_active
                        && (t.team.to_uppercase() == team_target
                            || t.role.to_uppercase() == task.required_role)
                })
                .collect();

            if eligible.is_empty() {
                return Err(AppError::UnprocessableEntity(format!(
                    "NO_ELIGIBLE_ASSIGNEE: No active eligible technician found for required role '{}'",
                    task.required_role
                )));
            }

            // Pick highest scoring (lowest active_task_count)
            let mut sorted = eligible;
            sorted.sort_by_key(|t| t.active_task_count);
            (*sorted[0]).clone()
        };

        let notification_id = format!(
            "NOTIF-{}",
            &uuid::Uuid::new_v4().to_string()[..8].to_uppercase()
        );
        let now = Utc::now().to_rfc3339();

        let mut tx = pool.begin().await?;

        // 1. Update task assignment & status
        sqlx::query("UPDATE tasks SET assigned_to = ?, assigned_by = ?, status = 'assigned', updated_at = ? WHERE id = ?")
            .bind(&selected_tech.id)
            .bind(actor_id)
            .bind(&now)
            .bind(task_id)
            .execute(&mut *tx)
            .await?;

        // 2. Create notification record
        let notif_msg = format!(
            "Task {} assigned to technician {} ({})",
            task_id, selected_tech.name, selected_tech.id
        );
        sqlx::query(
            r#"
            INSERT INTO task_notifications (
                id, task_id, recipient_id, channel, message, created_at
            ) VALUES (?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&notification_id)
        .bind(task_id)
        .bind(&selected_tech.id)
        .bind("internal")
        .bind(&notif_msg)
        .bind(&now)
        .execute(&mut *tx)
        .await?;

        // 3. Audit events
        log_audit_event_tx(
            &mut *tx,
            "TASK_ASSIGNED",
            "task",
            task_id,
            actor_id,
            json!({
                "incident_id": task.incident_id,
                "assigned_to": selected_tech.id,
                "technician_name": selected_tech.name,
                "assigned_by": actor_id,
                "previous_status": task.status
            }),
        )
        .await?;

        log_audit_event_tx(
            &mut *tx,
            "TASK_NOTIFICATION_RECORDED",
            "notification",
            &notification_id,
            actor_id,
            json!({
                "incident_id": task.incident_id,
                "task_id": task_id,
                "recipient_id": selected_tech.id,
                "channel": "internal"
            }),
        )
        .await?;

        tx.commit().await?;

        Self::get_task_by_id(pool, task_id).await
    }

    pub async fn accept_task(
        pool: &DbPool,
        task_id: &str,
        actor_id: &str,
    ) -> Result<TaskResponse, AppError> {
        let task = sqlx::query_as::<_, TaskRow>("SELECT * FROM tasks WHERE id = ?")
            .bind(task_id)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("TASK_NOT_FOUND: Task {} not found", task_id))
            })?;

        if task.status != "assigned" {
            return Err(AppError::Conflict(format!(
                "INVALID_TASK_STATE: Task must be 'assigned' to accept, current state '{}'",
                task.status
            )));
        }

        if let Some(assignee) = &task.assigned_to {
            if assignee != actor_id && actor_id != "SYSTEM" {
                return Err(AppError::Forbidden(format!(
                    "UNAUTHORIZED_ACTOR: Actor {} is not assigned to task {}",
                    actor_id, task_id
                )));
            }
        }

        let now = Utc::now().to_rfc3339();
        let mut tx = pool.begin().await?;

        sqlx::query(
            "UPDATE tasks SET status = 'accepted', updated_at = ? WHERE id = ?",
        )
        .bind(&now)
        .bind(task_id)
        .execute(&mut *tx)
        .await?;

        log_audit_event_tx(
            &mut *tx,
            "TASK_ACCEPTED",
            "task",
            task_id,
            actor_id,
            json!({
                "incident_id": task.incident_id,
                "previous_status": task.status,
                "new_status": "accepted",
                "accepted_at": now
            }),
        )
        .await?;

        tx.commit().await?;
        Self::get_task_by_id(pool, task_id).await
    }

    pub async fn start_task(
        pool: &DbPool,
        task_id: &str,
        actor_id: &str,
    ) -> Result<TaskResponse, AppError> {
        let task = sqlx::query_as::<_, TaskRow>("SELECT * FROM tasks WHERE id = ?")
            .bind(task_id)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("TASK_NOT_FOUND: Task {} not found", task_id))
            })?;

        if task.status != "assigned" && task.status != "accepted" {
            if task.status == "in_progress" {
                return Self::get_task_by_id(pool, task_id).await;
            }
            return Err(AppError::Conflict(format!(
                "INVALID_TASK_STATE: Cannot start task in status '{}'",
                task.status
            )));
        }

        // Verify actor is assignee or supervisor
        if let Some(assignee) = &task.assigned_to {
            if assignee != actor_id && actor_id != "SYSTEM" && actor_id != "supervisor-01" {
                return Err(AppError::Forbidden(format!(
                    "UNAUTHORIZED_ACTOR: Actor {} is not the assigned technician ({})",
                    actor_id, assignee
                )));
            }
        }

        let now = Utc::now().to_rfc3339();

        let mut tx = pool.begin().await?;

        sqlx::query(
            "UPDATE tasks SET status = 'in_progress', started_at = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&now)
        .bind(&now)
        .bind(task_id)
        .execute(&mut *tx)
        .await?;

        log_audit_event_tx(
            &mut *tx,
            "TASK_STARTED",
            "task",
            task_id,
            actor_id,
            json!({
                "incident_id": task.incident_id,
                "previous_status": "assigned",
                "new_status": "in_progress",
                "started_at": now
            }),
        )
        .await?;

        tx.commit().await?;

        Self::get_task_by_id(pool, task_id).await
    }

    pub async fn complete_task(
        pool: &DbPool,
        task_id: &str,
        actor_id: &str,
    ) -> Result<TaskResponse, AppError> {
        let task = sqlx::query_as::<_, TaskRow>("SELECT * FROM tasks WHERE id = ?")
            .bind(task_id)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("TASK_NOT_FOUND: Task {} not found", task_id))
            })?;

        if task.status != "in_progress" {
            if task.status == "awaiting_verification" {
                return Self::get_task_by_id(pool, task_id).await;
            }
            return Err(AppError::Conflict(format!(
                "INVALID_TASK_STATE: Cannot complete task in status '{}'",
                task.status
            )));
        }

        let now = Utc::now().to_rfc3339();

        let mut tx = pool.begin().await?;

        // Move to awaiting_verification (Slice F hard boundary: does NOT resolve Incident)
        sqlx::query("UPDATE tasks SET status = 'awaiting_verification', completed_at = ?, updated_at = ? WHERE id = ?")
            .bind(&now)
            .bind(&now)
            .bind(task_id)
            .execute(&mut *tx)
            .await?;

        log_audit_event_tx(
            &mut *tx,
            "TASK_COMPLETED",
            "task",
            task_id,
            actor_id,
            json!({
                "incident_id": task.incident_id,
                "previous_status": "in_progress",
                "new_status": "awaiting_verification",
                "completed_at": now
            }),
        )
        .await?;

        tx.commit().await?;

        Self::get_task_by_id(pool, task_id).await
    }

    pub async fn get_task_by_id(pool: &DbPool, task_id: &str) -> Result<TaskResponse, AppError> {
        let task = sqlx::query_as::<_, TaskRow>("SELECT * FROM tasks WHERE id = ?")
            .bind(task_id)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("TASK_NOT_FOUND: Task {} not found", task_id))
            })?;

        let approval_rows = sqlx::query_as::<_, TaskApprovalRow>(
            "SELECT * FROM task_approvals WHERE task_id = ? ORDER BY created_at ASC",
        )
        .bind(task_id)
        .fetch_all(pool)
        .await?;

        let notif_rows = sqlx::query_as::<_, TaskNotificationRow>(
            "SELECT * FROM task_notifications WHERE task_id = ? ORDER BY created_at ASC",
        )
        .bind(task_id)
        .fetch_all(pool)
        .await?;

        let approvals = approval_rows
            .into_iter()
            .map(|r| TaskApprovalResponse {
                id: r.id,
                task_id: r.task_id,
                incident_id: r.incident_id,
                approver_id: r.approver_id,
                approver_role: r.approver_role,
                approval_status: r.approval_status,
                comments: r.comments,
                created_at: r.created_at,
            })
            .collect();

        let notifications = notif_rows
            .into_iter()
            .map(|r| TaskNotificationResponse {
                id: r.id,
                task_id: r.task_id,
                recipient_id: r.recipient_id,
                channel: r.channel,
                message: r.message,
                created_at: r.created_at,
            })
            .collect();

        Ok(TaskResponse {
            id: task.id,
            incident_id: task.incident_id,
            policy_evaluation_id: task.policy_evaluation_id,
            decision_id: task.decision_id,
            context_id: task.context_id,
            title: task.title,
            description: task.description,
            assigned_to: task.assigned_to,
            assigned_by: task.assigned_by,
            required_role: task.required_role,
            status: task.status,
            created_at: task.created_at,
            updated_at: task.updated_at,
            started_at: task.started_at,
            completed_at: task.completed_at,
            approvals,
            notifications,
        })
    }

    pub async fn list_tasks(
        pool: &DbPool,
        incident_id: Option<&str>,
        status: Option<&str>,
        assigned_to: Option<&str>,
    ) -> Result<Vec<TaskResponse>, AppError> {
        let mut query = "SELECT id FROM tasks WHERE 1=1".to_string();
        if incident_id.is_some() {
            query.push_str(" AND incident_id = ?");
        }
        if status.is_some() {
            query.push_str(" AND status = ?");
        }
        if assigned_to.is_some() {
            query.push_str(" AND assigned_to = ?");
        }
        query.push_str(" ORDER BY created_at DESC LIMIT 100");

        let mut q = sqlx::query_as::<_, (String,)>(&query);
        if let Some(inc) = incident_id {
            q = q.bind(inc);
        }
        if let Some(st) = status {
            q = q.bind(st);
        }
        if let Some(ass) = assigned_to {
            q = q.bind(ass);
        }

        let task_ids = q.fetch_all(pool).await?;

        let mut results = Vec::new();
        for (id,) in task_ids {
            if let Ok(resp) = Self::get_task_by_id(pool, &id).await {
                results.push(resp);
            }
        }

        Ok(results)
    }
}
