use crate::ai::gemini_evidence::GeminiEvidenceAnalyzer;
use crate::audit::log_audit_event_tx;
use crate::config::Config;
use crate::db::DbPool;
use crate::domain::evidence::{
    EvidenceAnalysisResponse, EvidenceAnalysisRow, EvidenceResponse, EvidenceRow, EvidenceType,
};
use crate::domain::incident::Incident;
use crate::domain::policy::{ActorAuthority, IncidentPolicyEvaluationRow};
use crate::domain::task::{TaskResponse, TaskRow};
use crate::domain::verification::VerificationResponse;
use crate::errors::AppError;
use crate::storage::local::LocalEvidenceStorage;
use crate::storage::EvidenceStorage;
use crate::verification::engine::VerificationEngine;
use crate::workflow::outcome_service::OutcomeService;
use crate::workflow::task_service::TaskWorkflowService;
use chrono::Utc;
use serde_json::json;
use std::sync::Arc;

pub struct VerificationWorkflowService;

impl VerificationWorkflowService {
    pub async fn upload_evidence(
        pool: &DbPool,
        config: &Arc<Config>,
        task_id: &str,
        submitted_by: &str,
        evidence_type_str: &str,
        filename: &str,
        mime_type: &str,
        file_bytes: &[u8],
        metadata_val: serde_json::Value,
    ) -> Result<EvidenceResponse, AppError> {
        // 1. Fetch Task
        let task = sqlx::query_as::<_, TaskRow>("SELECT * FROM tasks WHERE id = ?")
            .bind(task_id)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("TASK_NOT_FOUND: Task {} not found", task_id))
            })?;

        // Validate state
        if task.status == "pending_approval" || task.status == "verified" {
            return Err(AppError::Conflict(format!(
                "INVALID_TASK_STATE: Cannot submit evidence for task in status '{}'",
                task.status
            )));
        }

        // Validate File Size & MIME type
        let max_size: usize = 10 * 1024 * 1024; // 10 MB
        if file_bytes.len() > max_size {
            return Err(AppError::BadRequest(format!(
                "FILE_TOO_LARGE: Evidence file size {} exceeds maximum 10MB limit",
                file_bytes.len()
            )));
        }

        let ev_type = EvidenceType::from_str(evidence_type_str);
        let valid_mimes = vec![
            "image/jpeg",
            "image/png",
            "image/webp",
            "application/json",
            "text/plain",
        ];
        if !valid_mimes.contains(&mime_type) && !mime_type.starts_with("image/") {
            return Err(AppError::BadRequest(format!(
                "INVALID_MIME_TYPE: Unsupported MIME type '{}'",
                mime_type
            )));
        }

        let evidence_id = format!(
            "EV-{}",
            &uuid::Uuid::new_v4().to_string()[..8].to_uppercase()
        );
        let checksum = LocalEvidenceStorage::compute_sha256(file_bytes);
        let storage = LocalEvidenceStorage::new(&config.uploads_dir);

        let storage_ref = storage
            .store_file(
                &task.incident_id,
                task_id,
                &evidence_id,
                filename,
                file_bytes,
            )
            .await?;

        let now = Utc::now().to_rfc3339();
        let metadata_str =
            serde_json::to_string(&metadata_val).unwrap_or_else(|_| "{}".to_string());

        let mut tx = pool.begin().await?;

        // 2. Insert Evidence record
        sqlx::query(
            r#"
            INSERT INTO evidence (
                id, task_id, incident_id, submitted_by, evidence_type,
                storage_reference, mime_type, file_size, checksum,
                submitted_at, metadata, status
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&evidence_id)
        .bind(task_id)
        .bind(&task.incident_id)
        .bind(submitted_by)
        .bind(ev_type.as_str())
        .bind(&storage_ref)
        .bind(mime_type)
        .bind(file_bytes.len() as i64)
        .bind(&checksum)
        .bind(&now)
        .bind(&metadata_str)
        .bind("submitted")
        .execute(&mut *tx)
        .await?;

        // 3. Audit event
        log_audit_event_tx(
            &mut *tx,
            "EVIDENCE_SUBMITTED",
            "evidence",
            &evidence_id,
            submitted_by,
            json!({
                "task_id": task_id,
                "incident_id": task.incident_id,
                "evidence_type": ev_type.as_str(),
                "storage_reference": storage_ref,
                "checksum": checksum
            }),
        )
        .await?;

        tx.commit().await?;

        // 4. Trigger Gemini Evidence Analysis
        let file_text = String::from_utf8_lossy(file_bytes);
        let combined_meta = format!("{} {}", metadata_str, file_text);

        let analyzer = GeminiEvidenceAnalyzer::new(config);
        let analysis_res = analyzer
            .analyze_evidence(
                ev_type.as_str(),
                mime_type,
                file_bytes,
                &combined_meta,
                &format!("{} | {}", task.title, task.description),
            )
            .await?;

        let analysis_id = format!(
            "EVA-{}",
            &uuid::Uuid::new_v4().to_string()[..8].to_uppercase()
        );
        let obs_json = serde_json::to_string(&analysis_res.observations).unwrap_or_default();
        let comp_json = serde_json::to_string(&analysis_res.completion_cues).unwrap_or_default();
        let risk_json = serde_json::to_string(&analysis_res.risk_cues).unwrap_or_default();
        let contra_json = serde_json::to_string(&analysis_res.contradictions).unwrap_or_default();

        let mut tx = pool.begin().await?;

        sqlx::query(
            r#"
            INSERT INTO evidence_analyses (
                id, evidence_id, task_id, model_provider, model_version,
                observations, completion_cues, risk_cues, contradictions,
                confidence, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&analysis_id)
        .bind(&evidence_id)
        .bind(task_id)
        .bind(&analysis_res.provider)
        .bind(&config.gemini_model)
        .bind(&obs_json)
        .bind(&comp_json)
        .bind(&risk_json)
        .bind(&contra_json)
        .bind(analysis_res.confidence)
        .bind(&now)
        .execute(&mut *tx)
        .await?;

        // Update evidence status to analyzed
        sqlx::query("UPDATE evidence SET status = 'analyzed' WHERE id = ?")
            .bind(&evidence_id)
            .execute(&mut *tx)
            .await?;

        log_audit_event_tx(
            &mut *tx,
            "EVIDENCE_ANALYZED",
            "evidence",
            &evidence_id,
            "system:gemini_analyzer",
            json!({
                "incident_id": task.incident_id,
                "task_id": task_id,
                "analysis_id": analysis_id,
                "confidence": analysis_res.confidence,
                "contradictions_count": analysis_res.contradictions.len()
            }),
        )
        .await?;

        tx.commit().await?;

        Self::get_evidence_by_id(pool, &evidence_id).await
    }

    pub async fn get_evidence_by_id(
        pool: &DbPool,
        evidence_id: &str,
    ) -> Result<EvidenceResponse, AppError> {
        let ev = sqlx::query_as::<_, EvidenceRow>("SELECT * FROM evidence WHERE id = ?")
            .bind(evidence_id)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Evidence {} not found", evidence_id)))?;

        let analysis_row = sqlx::query_as::<_, EvidenceAnalysisRow>(
            "SELECT * FROM evidence_analyses WHERE evidence_id = ? ORDER BY created_at DESC LIMIT 1",
        )
        .bind(evidence_id)
        .fetch_optional(pool)
        .await?;

        let analysis = analysis_row.map(|r| EvidenceAnalysisResponse {
            id: r.id,
            evidence_id: r.evidence_id,
            task_id: r.task_id,
            model_provider: r.model_provider,
            model_version: r.model_version,
            observations: serde_json::from_str(&r.observations).unwrap_or_default(),
            completion_cues: serde_json::from_str(&r.completion_cues).unwrap_or_default(),
            risk_cues: serde_json::from_str(&r.risk_cues).unwrap_or_default(),
            contradictions: serde_json::from_str(&r.contradictions).unwrap_or_default(),
            confidence: r.confidence,
            created_at: r.created_at,
        });

        let metadata_val: serde_json::Value =
            serde_json::from_str(&ev.metadata).unwrap_or(json!({}));

        Ok(EvidenceResponse {
            id: ev.id,
            task_id: ev.task_id,
            incident_id: ev.incident_id,
            submitted_by: ev.submitted_by,
            evidence_type: ev.evidence_type,
            storage_reference: ev.storage_reference,
            mime_type: ev.mime_type,
            file_size: ev.file_size,
            checksum: ev.checksum,
            submitted_at: ev.submitted_at,
            metadata: metadata_val,
            status: ev.status,
            analysis,
        })
    }

    pub async fn list_evidence_for_task(
        pool: &DbPool,
        task_id: &str,
    ) -> Result<Vec<EvidenceResponse>, AppError> {
        let rows = sqlx::query_as::<_, (String,)>(
            "SELECT id FROM evidence WHERE task_id = ? ORDER BY submitted_at ASC",
        )
        .bind(task_id)
        .fetch_all(pool)
        .await?;

        let mut results = Vec::new();
        for (id,) in rows {
            if let Ok(ev) = Self::get_evidence_by_id(pool, &id).await {
                results.push(ev);
            }
        }
        Ok(results)
    }

    pub async fn evaluate_verification(
        pool: &DbPool,
        _config: &Arc<Config>,
        task_id: &str,
    ) -> Result<VerificationResponse, AppError> {
        let task = sqlx::query_as::<_, TaskRow>("SELECT * FROM tasks WHERE id = ?")
            .bind(task_id)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("TASK_NOT_FOUND: Task {} not found", task_id))
            })?;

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

        let incident = sqlx::query_as::<_, Incident>(
            "SELECT id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at FROM incidents WHERE id = ?",
        )
        .bind(&task.incident_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Incident {} not found", task.incident_id)))?;

        let raw_lower = incident.raw_signal.to_lowercase();
        let is_safety_critical = raw_lower.contains("spark")
            || raw_lower.contains("fire")
            || raw_lower.contains("chemical");

        let evidence_list = sqlx::query_as::<_, EvidenceRow>(
            "SELECT * FROM evidence WHERE task_id = ? ORDER BY submitted_at ASC",
        )
        .bind(task_id)
        .fetch_all(pool)
        .await?;

        let evidence_analyses = sqlx::query_as::<_, EvidenceAnalysisRow>(
            "SELECT * FROM evidence_analyses WHERE task_id = ? ORDER BY created_at ASC",
        )
        .bind(task_id)
        .fetch_all(pool)
        .await?;

        let eval_result = VerificationEngine::evaluate(
            &task,
            &policy_eval.result,
            &evidence_list,
            &evidence_analyses,
            is_safety_critical,
        );

        let verif_id = format!(
            "VRF-{}",
            &uuid::Uuid::new_v4().to_string()[..8].to_uppercase()
        );
        let now = Utc::now().to_rfc3339();
        let rule_trace_json = serde_json::to_string(&eval_result.rule_trace).unwrap_or_default();
        let ev_ids_json = serde_json::to_string(&eval_result.evidence_ids).unwrap_or_default();
        let chk_status_json =
            serde_json::to_string(&eval_result.checklist_status).unwrap_or_default();

        let mut tx = pool.begin().await?;

        sqlx::query(
            r#"
            INSERT INTO verifications (
                id, task_id, incident_id, verifier_id, verifier_role,
                result, verification_rule_version, rule_trace,
                evidence_ids, checklist_status, comments, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&verif_id)
        .bind(task_id)
        .bind(&task.incident_id)
        .bind("system:verification_engine")
        .bind("SYSTEM")
        .bind(eval_result.result.as_str())
        .bind("VRF-CAMPUSOPS-v1.0")
        .bind(&rule_trace_json)
        .bind(&ev_ids_json)
        .bind(&chk_status_json)
        .bind(None::<String>)
        .bind(&now)
        .execute(&mut *tx)
        .await?;

        log_audit_event_tx(
            &mut *tx,
            "VERIFICATION_EVALUATED",
            "verification",
            &verif_id,
            "system:verification_engine",
            json!({
                "task_id": task_id,
                "incident_id": task.incident_id,
                "result": eval_result.result.as_str(),
                "evidence_count": evidence_list.len()
            }),
        )
        .await?;

        tx.commit().await?;

        Ok(VerificationResponse {
            id: verif_id,
            task_id: task_id.to_string(),
            incident_id: task.incident_id,
            verifier_id: "system:verification_engine".to_string(),
            verifier_role: "SYSTEM".to_string(),
            result: eval_result.result.as_str().to_string(),
            verification_rule_version: "VRF-CAMPUSOPS-v1.0".to_string(),
            rule_trace: eval_result.rule_trace,
            evidence_ids: eval_result.evidence_ids,
            checklist_status: eval_result.checklist_status,
            comments: None,
            created_at: now,
        })
    }

    pub async fn verify_task_approval(
        pool: &DbPool,
        _config: &Arc<Config>,
        task_id: &str,
        comments: Option<String>,
        verifier_id: &str,
        verifier_authority_str: &str,
    ) -> Result<TaskResponse, AppError> {
        Self::verify_task_approval_with_override(pool, _config, task_id, comments, verifier_id, verifier_authority_str, None).await
    }

    pub async fn verify_task_approval_with_override(
        pool: &DbPool,
        _config: &Arc<Config>,
        task_id: &str,
        comments: Option<String>,
        verifier_id: &str,
        verifier_authority_str: &str,
        override_reason: Option<String>,
    ) -> Result<TaskResponse, AppError> {
        let authority = ActorAuthority::from_str(verifier_authority_str);
        if authority < ActorAuthority::Supervisor {
            return Err(AppError::Forbidden(format!(
                "UNAUTHORIZED_ACTOR: Actor {} with authority '{}' is not authorized to approve verification. Requires Supervisor authority.",
                verifier_id, verifier_authority_str
            )));
        }

        let task = sqlx::query_as::<_, TaskRow>("SELECT * FROM tasks WHERE id = ?")
            .bind(task_id)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("TASK_NOT_FOUND: Task {} not found", task_id))
            })?;

        if task.status == "verified" {
            return TaskWorkflowService::get_task_by_id(pool, task_id).await;
        }

        // Run evaluation
        let verif_eval = Self::evaluate_verification(pool, _config, task_id).await?;
        let override_reason = override_reason.map(|r| r.trim().to_string()).filter(|r| r.len() >= 5);
        let overriding = verif_eval.result == "REWORK_REQUIRED" && override_reason.is_some();
        if overriding {
            if authority < ActorAuthority::FacilitiesManager {
                return Err(AppError::Forbidden(format!(
                    "UNAUTHORIZED_ACTOR: Overriding an automated proof rejection requires Admin or Facilities Manager authority (actor has '{}')",
                    verifier_authority_str
                )));
            }
            crate::audit::log_audit_event(
                pool,
                "VERIFICATION_OVERRIDE",
                "task",
                task_id,
                verifier_id,
                json!({
                    "incident_id": task.incident_id,
                    "automated_result": verif_eval.result,
                    "automated_findings": verif_eval.rule_trace.iter().filter(|r| r.matched).map(|r| r.effect.clone()).collect::<Vec<_>>(),
                    "override_reason": override_reason,
                    "authority": authority.to_string(),
                }),
            )
            .await?;
        } else if verif_eval.result == "EVIDENCE_INCOMPLETE"
            || verif_eval.result == "REWORK_REQUIRED"
            || verif_eval.result == "REJECTED"
        {
            return Err(AppError::Conflict(format!(
                "VERIFICATION_FAILED: Cannot approve task verification with result '{}'",
                verif_eval.result
            )));
        }

        let approval_verif_id = format!(
            "VRF-APP-{}",
            &uuid::Uuid::new_v4().to_string()[..8].to_uppercase()
        );
        let now = Utc::now().to_rfc3339();

        let mut tx = pool.begin().await?;

        // 1. Insert verification approval record
        sqlx::query(
            r#"
            INSERT INTO verifications (
                id, task_id, incident_id, verifier_id, verifier_role,
                result, verification_rule_version, rule_trace,
                evidence_ids, checklist_status, comments, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&approval_verif_id)
        .bind(task_id)
        .bind(&task.incident_id)
        .bind(verifier_id)
        .bind(authority.to_string())
        .bind("VERIFIED")
        .bind("VRF-CAMPUSOPS-v1.0")
        .bind(serde_json::to_string(&verif_eval.rule_trace).unwrap_or_default())
        .bind(serde_json::to_string(&verif_eval.evidence_ids).unwrap_or_default())
        .bind(serde_json::to_string(&verif_eval.checklist_status).unwrap_or_default())
        .bind(comments.as_deref())
        .bind(&now)
        .execute(&mut *tx)
        .await?;

        // 2. Update Task status to verified
        sqlx::query("UPDATE tasks SET status = 'verified', updated_at = ? WHERE id = ?")
            .bind(&now)
            .bind(task_id)
            .execute(&mut *tx)
            .await?;

        // 3. Update Incident status to RESOLVED! (Core Slice G Resolution Gate)
        sqlx::query("UPDATE incidents SET status = 'resolved', updated_at = ? WHERE id = ?")
            .bind(&now)
            .bind(&task.incident_id)
            .execute(&mut *tx)
            .await?;

        // 4. Audit events
        log_audit_event_tx(
            &mut *tx,
            "VERIFICATION_APPROVED",
            "verification",
            &approval_verif_id,
            verifier_id,
            json!({
                "task_id": task_id,
                "incident_id": task.incident_id,
                "verifier_role": authority.to_string()
            }),
        )
        .await?;

        log_audit_event_tx(
            &mut *tx,
            "TASK_VERIFIED",
            "task",
            task_id,
            verifier_id,
            json!({
                "incident_id": task.incident_id,
                "new_status": "verified"
            }),
        )
        .await?;

        log_audit_event_tx(
            &mut *tx,
            "INCIDENT_RESOLVED",
            "incident",
            &task.incident_id,
            verifier_id,
            json!({
                "task_id": task_id,
                "verification_id": approval_verif_id,
                "new_status": "resolved"
            }),
        )
        .await?;

        // 5. Record canonical Outcome atomically (Slice H Operational Memory bridge)
        let res_type = if verifier_id == "system:verification_engine" || verifier_id == "system" {
            "AUTOMATED_VERIFIED"
        } else {
            "SUPERVISOR_VERIFIED"
        };
        OutcomeService::record_outcome_in_tx(
            &mut tx,
            &task.incident_id,
            task_id,
            &approval_verif_id,
            "VERIFIED",
            res_type,
            verifier_id,
            &authority.to_string(),
            comments.clone(),
        )
        .await?;

        tx.commit().await?;

        TaskWorkflowService::get_task_by_id(pool, task_id).await
    }

    pub async fn request_rework(
        pool: &DbPool,
        _config: &Arc<Config>,
        task_id: &str,
        reason: &str,
        actor_id: &str,
        actor_authority_str: &str,
    ) -> Result<TaskResponse, AppError> {
        let authority = ActorAuthority::from_str(actor_authority_str);
        if authority < ActorAuthority::Supervisor {
            return Err(AppError::Forbidden(format!(
                "UNAUTHORIZED_ACTOR: Actor {} with authority '{}' is not authorized to request rework",
                actor_id, actor_authority_str
            )));
        }

        let task = sqlx::query_as::<_, TaskRow>("SELECT * FROM tasks WHERE id = ?")
            .bind(task_id)
            .fetch_optional(pool)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("TASK_NOT_FOUND: Task {} not found", task_id))
            })?;

        let rework_verif_id = format!(
            "VRF-REW-{}",
            &uuid::Uuid::new_v4().to_string()[..8].to_uppercase()
        );
        let now = Utc::now().to_rfc3339();

        let mut tx = pool.begin().await?;

        // 1. Insert verification record with REWORK_REQUIRED
        sqlx::query(
            r#"
            INSERT INTO verifications (
                id, task_id, incident_id, verifier_id, verifier_role,
                result, verification_rule_version, rule_trace,
                evidence_ids, checklist_status, comments, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&rework_verif_id)
        .bind(task_id)
        .bind(&task.incident_id)
        .bind(actor_id)
        .bind(authority.to_string())
        .bind("REWORK_REQUIRED")
        .bind("VRF-CAMPUSOPS-v1.0")
        .bind("[]")
        .bind("[]")
        .bind("{}")
        .bind(reason)
        .bind(&now)
        .execute(&mut *tx)
        .await?;

        // 2. Transition Task status back to in_progress (rework requested)
        sqlx::query("UPDATE tasks SET status = 'in_progress', updated_at = ? WHERE id = ?")
            .bind(&now)
            .bind(task_id)
            .execute(&mut *tx)
            .await?;

        // 3. Audit event
        log_audit_event_tx(
            &mut *tx,
            "REWORK_REQUESTED",
            "task",
            task_id,
            actor_id,
            json!({
                "reason": reason,
                "previous_status": task.status,
                "new_status": "in_progress"
            }),
        )
        .await?;

        tx.commit().await?;

        TaskWorkflowService::get_task_by_id(pool, task_id).await
    }
}
