use sqlx::{sqlite::SqlitePoolOptions, Pool, Sqlite};
use tracing::info;

pub type DbPool = Pool<Sqlite>;

pub async fn init_db(database_url: &str) -> Result<DbPool, sqlx::Error> {
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;

    run_migrations(&pool).await?;
    crate::workflow::lifecycle_service::ensure_schema(&pool).await?;
    crate::workflow::autopilot::ensure_schema(&pool).await?;

    let count: Option<i64> = sqlx::query_scalar("SELECT COUNT(*) FROM incidents")
        .fetch_optional(&pool)
        .await
        .unwrap_or(Some(0));

    let is_demo_mode = std::env::var("DEMO_MODE")
        .map(|v| v != "false" && v != "0" && v != "production")
        .unwrap_or(true);

    if count.unwrap_or(0) == 0 && is_demo_mode {
        info!("Demo database is empty (0 incidents). Auto-seeding canonical operational dataset...");
        if let Err(e) = crate::http::handlers::demo::seed_canonical_data(&pool).await {
            tracing::warn!("Auto-seeding database failed: {:?}", e);
        }
    }

    info!("Database initialized successfully");
    Ok(pool)
}

async fn run_migrations(pool: &DbPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            role TEXT NOT NULL,
            team TEXT NOT NULL,
            scope TEXT NOT NULL,
            is_active INTEGER NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_users_role ON users (role);
        CREATE INDEX IF NOT EXISTS ix_users_team ON users (team);

        CREATE TABLE IF NOT EXISTS incidents (
            id TEXT PRIMARY KEY,
            raw_signal TEXT NOT NULL,
            reporter_id TEXT,
            location_id TEXT,
            asset_id TEXT,
            status TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_incidents_status ON incidents (status);
        CREATE INDEX IF NOT EXISTS ix_incidents_location_id ON incidents (location_id);
        CREATE INDEX IF NOT EXISTS ix_incidents_asset_id ON incidents (asset_id);

        CREATE TABLE IF NOT EXISTS audit_events (
            id TEXT PRIMARY KEY,
            event_type TEXT NOT NULL,
            resource_type TEXT NOT NULL,
            resource_id TEXT NOT NULL,
            actor_id TEXT NOT NULL,
            timestamp TEXT NOT NULL,
            details TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_audit_events_event_type ON audit_events (event_type);
        CREATE INDEX IF NOT EXISTS ix_audit_events_resource_id ON audit_events (resource_id);

        CREATE TABLE IF NOT EXISTS incident_understandings (
            id TEXT PRIMARY KEY,
            incident_id TEXT NOT NULL,
            model_provider TEXT NOT NULL,
            model_version TEXT NOT NULL,
            project_id TEXT NOT NULL,
            prompt_version TEXT NOT NULL,
            summary TEXT NOT NULL,
            language TEXT NOT NULL,
            category_candidate TEXT,
            issue_candidate TEXT,
            location_candidate TEXT NOT NULL,
            asset_candidate TEXT NOT NULL,
            structured_payload TEXT NOT NULL,
            confidence REAL NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (incident_id) REFERENCES incidents (id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS ix_incident_understandings_incident_id ON incident_understandings (incident_id);

        CREATE TABLE IF NOT EXISTS incident_contexts (
            id TEXT PRIMARY KEY,
            incident_id TEXT NOT NULL,
            context_version TEXT NOT NULL,
            knowledge_version TEXT NOT NULL,
            resolved_entities TEXT NOT NULL,
            relationships TEXT NOT NULL,
            relevant_facts TEXT NOT NULL,
            procedures TEXT NOT NULL,
            policies TEXT NOT NULL,
            people TEXT NOT NULL,
            assets TEXT NOT NULL,
            history TEXT NOT NULL,
            evidence TEXT NOT NULL,
            uncertainties TEXT NOT NULL,
            structured_payload TEXT NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (incident_id) REFERENCES incidents (id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS ix_incident_contexts_incident_id ON incident_contexts (incident_id);

        CREATE TABLE IF NOT EXISTS incident_decisions (
            id TEXT PRIMARY KEY,
            incident_id TEXT NOT NULL,
            context_id TEXT NOT NULL,
            model_provider TEXT NOT NULL,
            model_version TEXT NOT NULL,
            preset_version TEXT NOT NULL,
            recommended_priority TEXT NOT NULL,
            recommended_routing TEXT NOT NULL,
            requires_approval INTEGER NOT NULL,
            escalation_level TEXT NOT NULL,
            confidence REAL NOT NULL,
            reasoning TEXT NOT NULL,
            structured_payload TEXT NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (incident_id) REFERENCES incidents (id) ON DELETE CASCADE,
            FOREIGN KEY (context_id) REFERENCES incident_contexts (id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS ix_incident_decisions_incident_id ON incident_decisions (incident_id);

        CREATE TABLE IF NOT EXISTS incident_policy_evaluations (
            id TEXT PRIMARY KEY,
            incident_id TEXT NOT NULL,
            decision_id TEXT NOT NULL,
            context_id TEXT NOT NULL,
            policy_version TEXT NOT NULL,
            result TEXT NOT NULL,
            permitted_actions TEXT NOT NULL,
            blocked_actions TEXT NOT NULL,
            required_authority TEXT NOT NULL,
            matched_rules TEXT NOT NULL,
            rule_trace TEXT NOT NULL,
            conflict_details TEXT,
            created_at TEXT NOT NULL,
            FOREIGN KEY (incident_id) REFERENCES incidents (id) ON DELETE CASCADE,
            FOREIGN KEY (decision_id) REFERENCES incident_decisions (id) ON DELETE CASCADE,
            FOREIGN KEY (context_id) REFERENCES incident_contexts (id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS ix_policy_evaluations_incident_id ON incident_policy_evaluations (incident_id);

        CREATE TABLE IF NOT EXISTS tasks (
            id TEXT PRIMARY KEY,
            incident_id TEXT NOT NULL,
            policy_evaluation_id TEXT NOT NULL,
            decision_id TEXT NOT NULL,
            context_id TEXT NOT NULL,
            title TEXT NOT NULL,
            description TEXT NOT NULL,
            assigned_to TEXT,
            assigned_by TEXT,
            required_role TEXT NOT NULL,
            status TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            started_at TEXT,
            completed_at TEXT,
            FOREIGN KEY (incident_id) REFERENCES incidents (id) ON DELETE CASCADE,
            FOREIGN KEY (policy_evaluation_id) REFERENCES incident_policy_evaluations (id) ON DELETE CASCADE,
            FOREIGN KEY (decision_id) REFERENCES incident_decisions (id) ON DELETE CASCADE,
            FOREIGN KEY (context_id) REFERENCES incident_contexts (id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS ix_tasks_incident_id ON tasks (incident_id);
        CREATE INDEX IF NOT EXISTS ix_tasks_status ON tasks (status);
        CREATE INDEX IF NOT EXISTS ix_tasks_assigned_to ON tasks (assigned_to);

        CREATE TABLE IF NOT EXISTS task_approvals (
            id TEXT PRIMARY KEY,
            task_id TEXT NOT NULL,
            incident_id TEXT NOT NULL,
            approver_id TEXT NOT NULL,
            approver_role TEXT NOT NULL,
            approval_status TEXT NOT NULL,
            comments TEXT,
            created_at TEXT NOT NULL,
            FOREIGN KEY (task_id) REFERENCES tasks (id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS ix_task_approvals_task_id ON task_approvals (task_id);

        CREATE TABLE IF NOT EXISTS task_notifications (
            id TEXT PRIMARY KEY,
            task_id TEXT NOT NULL,
            recipient_id TEXT NOT NULL,
            channel TEXT NOT NULL,
            message TEXT NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (task_id) REFERENCES tasks (id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS ix_task_notifications_task_id ON task_notifications (task_id);

        CREATE TABLE IF NOT EXISTS evidence (
            id TEXT PRIMARY KEY,
            task_id TEXT NOT NULL,
            incident_id TEXT NOT NULL,
            submitted_by TEXT NOT NULL,
            evidence_type TEXT NOT NULL,
            storage_reference TEXT NOT NULL,
            mime_type TEXT NOT NULL,
            file_size INTEGER NOT NULL,
            checksum TEXT NOT NULL,
            submitted_at TEXT NOT NULL,
            metadata TEXT NOT NULL,
            status TEXT NOT NULL,
            FOREIGN KEY (task_id) REFERENCES tasks (id) ON DELETE CASCADE,
            FOREIGN KEY (incident_id) REFERENCES incidents (id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS ix_evidence_task_id ON evidence (task_id);
        CREATE INDEX IF NOT EXISTS ix_evidence_incident_id ON evidence (incident_id);

        CREATE TABLE IF NOT EXISTS evidence_analyses (
            id TEXT PRIMARY KEY,
            evidence_id TEXT NOT NULL,
            task_id TEXT NOT NULL,
            model_provider TEXT NOT NULL,
            model_version TEXT NOT NULL,
            observations TEXT NOT NULL,
            completion_cues TEXT NOT NULL,
            risk_cues TEXT NOT NULL,
            contradictions TEXT NOT NULL,
            confidence REAL NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (evidence_id) REFERENCES evidence (id) ON DELETE CASCADE,
            FOREIGN KEY (task_id) REFERENCES tasks (id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS ix_evidence_analyses_evidence_id ON evidence_analyses (evidence_id);

        CREATE TABLE IF NOT EXISTS verifications (
            id TEXT PRIMARY KEY,
            task_id TEXT NOT NULL,
            incident_id TEXT NOT NULL,
            verifier_id TEXT NOT NULL,
            verifier_role TEXT NOT NULL,
            result TEXT NOT NULL,
            verification_rule_version TEXT NOT NULL,
            rule_trace TEXT NOT NULL,
            evidence_ids TEXT NOT NULL,
            checklist_status TEXT NOT NULL,
            comments TEXT,
            created_at TEXT NOT NULL,
            FOREIGN KEY (task_id) REFERENCES tasks (id) ON DELETE CASCADE,
            FOREIGN KEY (incident_id) REFERENCES incidents (id) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS outcomes (
            id TEXT PRIMARY KEY,
            incident_id TEXT NOT NULL,
            task_id TEXT NOT NULL UNIQUE,
            verification_id TEXT NOT NULL,
            result TEXT NOT NULL,
            resolution_type TEXT NOT NULL,
            resolved_at TEXT NOT NULL,
            resolution_duration_seconds INTEGER,
            rework_count INTEGER NOT NULL,
            verification_status TEXT NOT NULL,
            actor_id TEXT NOT NULL,
            actor_role TEXT NOT NULL,
            asset_id TEXT,
            location_id TEXT,
            notes TEXT,
            created_at TEXT NOT NULL,
            FOREIGN KEY (incident_id) REFERENCES incidents (id) ON DELETE CASCADE,
            FOREIGN KEY (task_id) REFERENCES tasks (id) ON DELETE CASCADE,
            FOREIGN KEY (verification_id) REFERENCES verifications (id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS ix_outcomes_incident_id ON outcomes (incident_id);
        CREATE INDEX IF NOT EXISTS ix_outcomes_task_id ON outcomes (task_id);
        CREATE INDEX IF NOT EXISTS ix_outcomes_asset_id ON outcomes (asset_id);
        CREATE INDEX IF NOT EXISTS ix_outcomes_location_id ON outcomes (location_id);

        CREATE TABLE IF NOT EXISTS domain_events (
            id TEXT PRIMARY KEY,
            event_type TEXT NOT NULL,
            aggregate_type TEXT NOT NULL,
            aggregate_id TEXT NOT NULL,
            actor_id TEXT NOT NULL,
            correlation_id TEXT NOT NULL,
            causation_id TEXT,
            version TEXT NOT NULL DEFAULT 'v1.0',
            payload TEXT NOT NULL,
            created_at TEXT NOT NULL,
            processed INTEGER NOT NULL DEFAULT 0
        );
        CREATE INDEX IF NOT EXISTS ix_domain_events_event_type ON domain_events (event_type);
        CREATE INDEX IF NOT EXISTS ix_domain_events_aggregate ON domain_events (aggregate_type, aggregate_id);
        CREATE INDEX IF NOT EXISTS ix_domain_events_correlation_id ON domain_events (correlation_id);

        CREATE TABLE IF NOT EXISTS background_jobs (
            id TEXT PRIMARY KEY,
            job_type TEXT NOT NULL,
            payload_json TEXT NOT NULL,
            status TEXT NOT NULL,
            attempt_count INTEGER NOT NULL DEFAULT 0,
            max_retries INTEGER NOT NULL DEFAULT 3,
            created_at TEXT NOT NULL,
            started_at TEXT,
            completed_at TEXT,
            last_error TEXT
        );
        CREATE INDEX IF NOT EXISTS ix_background_jobs_status ON background_jobs (status);

        CREATE TABLE IF NOT EXISTS incoming_signals (
            id TEXT PRIMARY KEY,
            source TEXT NOT NULL,
            source_event_id TEXT NOT NULL,
            raw_content TEXT NOT NULL,
            normalized_payload TEXT NOT NULL,
            location_id TEXT,
            asset_id TEXT,
            status TEXT NOT NULL,
            incident_id TEXT,
            received_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_incoming_signals_source ON incoming_signals (source, source_event_id);
        CREATE INDEX IF NOT EXISTS ix_incoming_signals_status ON incoming_signals (status);

        CREATE TABLE IF NOT EXISTS proactive_recommendations (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            reason TEXT NOT NULL,
            supporting_evidence TEXT NOT NULL,
            affected_entity_id TEXT NOT NULL,
            affected_entity_type TEXT NOT NULL,
            confidence REAL NOT NULL,
            model_version TEXT NOT NULL,
            policy_implication TEXT NOT NULL,
            status TEXT NOT NULL,
            category_tag TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_proactive_recommendations_status ON proactive_recommendations (status);

        CREATE TABLE IF NOT EXISTS automation_rules (
            id TEXT PRIMARY KEY,
            rule_name TEXT NOT NULL,
            automation_level TEXT NOT NULL,
            trigger_condition TEXT NOT NULL,
            policy_rule_id TEXT NOT NULL,
            is_active INTEGER NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS automation_executions (
            id TEXT PRIMARY KEY,
            idempotency_key TEXT NOT NULL UNIQUE,
            rule_id TEXT NOT NULL,
            recommendation_id TEXT NOT NULL,
            automation_level TEXT NOT NULL,
            affected_entity_type TEXT NOT NULL,
            affected_entity_id TEXT NOT NULL,
            policy_evaluation_id TEXT,
            task_id TEXT,
            status TEXT NOT NULL,
            triggered_by TEXT NOT NULL,
            approved_by TEXT,
            evidence_summary TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_automation_executions_status ON automation_executions (status);
        CREATE INDEX IF NOT EXISTS ix_automation_executions_idempotency ON automation_executions (idempotency_key);

        CREATE TABLE IF NOT EXISTS institutional_memories (
            id TEXT PRIMARY KEY,
            entity_type TEXT NOT NULL,
            entity_id TEXT NOT NULL,
            intervention_type TEXT NOT NULL,
            status TEXT NOT NULL,
            incidents_resolved TEXT NOT NULL,
            sops_referenced TEXT NOT NULL,
            details TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_institutional_memories_entity ON institutional_memories (entity_type, entity_id);

        CREATE TABLE IF NOT EXISTS decision_contexts (
            id TEXT PRIMARY KEY,
            incident_id TEXT NOT NULL,
            incident_raw_signal TEXT NOT NULL,
            incident_priority TEXT NOT NULL DEFAULT 'P3',
            sla_remaining_minutes INTEGER,
            sla_risk_level TEXT NOT NULL DEFAULT 'NONE',
            location_id TEXT,
            asset_id TEXT,
            asset_recurrence_count INTEGER NOT NULL DEFAULT 0,
            asset_risk_level TEXT NOT NULL DEFAULT 'NORMAL',
            assigned_technician_id TEXT,
            assigned_technician_name TEXT,
            assigned_technician_active_tasks INTEGER NOT NULL DEFAULT 0,
            approval_required INTEGER NOT NULL DEFAULT 0,
            policy_rule_ids TEXT NOT NULL DEFAULT '[]',
            historical_resolution_minutes REAL,
            recurrence_pattern_id TEXT,
            assembled_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_decision_contexts_incident ON decision_contexts (incident_id);

        CREATE TABLE IF NOT EXISTS routing_recommendations (
            id TEXT PRIMARY KEY,
            incident_id TEXT NOT NULL,
            recommended_assignee_id TEXT,
            recommended_assignee_name TEXT,
            recommended_team TEXT,
            confidence REAL NOT NULL DEFAULT 0.0,
            explanation TEXT NOT NULL,
            alternatives TEXT NOT NULL DEFAULT '[]',
            policy_constraint TEXT NOT NULL DEFAULT '',
            requires_approval INTEGER NOT NULL DEFAULT 0,
            status TEXT NOT NULL DEFAULT 'PROPOSED',
            accepted_by TEXT,
            human_decision TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_routing_recs_incident ON routing_recommendations (incident_id);
        CREATE INDEX IF NOT EXISTS ix_routing_recs_status ON routing_recommendations (status);

        CREATE TABLE IF NOT EXISTS sla_dispatch_recommendations (
            id TEXT PRIMARY KEY,
            incident_id TEXT NOT NULL,
            sla_remaining_minutes INTEGER NOT NULL,
            sla_target_minutes INTEGER NOT NULL,
            risk_level TEXT NOT NULL,
            recommended_action TEXT NOT NULL,
            recommended_assignee_id TEXT,
            reasoning TEXT NOT NULL,
            evidence TEXT NOT NULL DEFAULT '[]',
            policy_constraint TEXT NOT NULL DEFAULT '',
            requires_approval INTEGER NOT NULL DEFAULT 0,
            status TEXT NOT NULL DEFAULT 'PROPOSED',
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_sla_dispatch_incident ON sla_dispatch_recommendations (incident_id);

        CREATE TABLE IF NOT EXISTS what_if_analyses (
            id TEXT PRIMARY KEY,
            incident_id TEXT NOT NULL,
            scenario_type TEXT NOT NULL,
            scenario_description TEXT NOT NULL,
            projected_consequences TEXT NOT NULL DEFAULT '[]',
            projected_sla_risk TEXT NOT NULL DEFAULT 'UNKNOWN',
            projected_workload_impact TEXT NOT NULL DEFAULT 'UNKNOWN',
            policy_permissibility TEXT NOT NULL DEFAULT 'UNKNOWN',
            blocking_constraints TEXT NOT NULL DEFAULT '[]',
            confidence REAL NOT NULL DEFAULT 0.0,
            important_notice TEXT NOT NULL DEFAULT 'THIS IS AN ANALYSIS ONLY. NO STATE WAS MODIFIED.',
            requested_by TEXT NOT NULL,
            analyzed_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_what_if_incident ON what_if_analyses (incident_id);

        CREATE TABLE IF NOT EXISTS decision_feedback (
            id TEXT PRIMARY KEY,
            incident_id TEXT NOT NULL,
            recommendation_id TEXT NOT NULL,
            recommendation_type TEXT NOT NULL,
            recommended_action TEXT NOT NULL,
            human_decision TEXT NOT NULL,
            human_modified_to TEXT,
            outcome TEXT,
            resolution_minutes REAL,
            sla_met INTEGER,
            recorded_by TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_decision_feedback_incident ON decision_feedback (incident_id);
        CREATE INDEX IF NOT EXISTS ix_decision_feedback_rec ON decision_feedback (recommendation_id);

        -- Phase 19: Operational Learning & Continuous Improvement
        CREATE TABLE IF NOT EXISTS learning_feedback_records (
            id TEXT PRIMARY KEY,
            incident_id TEXT NOT NULL,
            recommendation_type TEXT NOT NULL,
            ai_recommendation TEXT NOT NULL,
            human_decision TEXT NOT NULL,
            human_modified_choice TEXT,
            reason_code TEXT,
            reason_notes TEXT,
            execution_result TEXT,
            verification_result TEXT,
            final_outcome TEXT,
            resolution_time_minutes REAL,
            model_version TEXT NOT NULL DEFAULT 'gemini-1.5-pro',
            prompt_version TEXT NOT NULL DEFAULT 'v1.4',
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            recorded_by TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_learning_feedback_incident ON learning_feedback_records (incident_id);
        CREATE INDEX IF NOT EXISTS ix_learning_feedback_tenant ON learning_feedback_records (tenant_id);

        CREATE TABLE IF NOT EXISTS recommendation_quality_metrics (
            id TEXT PRIMARY KEY,
            target_name TEXT NOT NULL UNIQUE,
            total_recommendations INTEGER NOT NULL DEFAULT 0,
            accepted_count INTEGER NOT NULL DEFAULT 0,
            modified_count INTEGER NOT NULL DEFAULT 0,
            rejected_count INTEGER NOT NULL DEFAULT 0,
            fallback_count INTEGER NOT NULL DEFAULT 0,
            human_correction_count INTEGER NOT NULL DEFAULT 0,
            acceptance_rate REAL NOT NULL DEFAULT 0.0,
            modification_rate REAL NOT NULL DEFAULT 0.0,
            rejection_rate REAL NOT NULL DEFAULT 0.0,
            avg_resolution_minutes REAL NOT NULL DEFAULT 0.0,
            sla_adherence_rate REAL NOT NULL DEFAULT 0.0,
            avg_latency_ms REAL NOT NULL DEFAULT 120.0,
            last_updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS learning_signals (
            id TEXT PRIMARY KEY,
            signal_type TEXT NOT NULL,
            description TEXT NOT NULL,
            affected_workflow TEXT NOT NULL,
            frequency INTEGER NOT NULL DEFAULT 1,
            observation_window_days INTEGER NOT NULL DEFAULT 30,
            confidence REAL NOT NULL DEFAULT 0.85,
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS improvement_proposals (
            id TEXT PRIMARY KEY,
            signal_id TEXT,
            title TEXT NOT NULL,
            description TEXT NOT NULL,
            evidence TEXT NOT NULL,
            affected_workflow TEXT NOT NULL,
            frequency INTEGER NOT NULL DEFAULT 1,
            observation_window TEXT NOT NULL DEFAULT '30d',
            confidence REAL NOT NULL DEFAULT 0.85,
            supporting_records TEXT NOT NULL DEFAULT '[]',
            recommended_improvement TEXT NOT NULL,
            expected_effect TEXT NOT NULL,
            risk_score REAL NOT NULL DEFAULT 0.1,
            status TEXT NOT NULL DEFAULT 'PENDING',
            reviewed_by TEXT,
            reviewed_at TEXT,
            review_notes TEXT,
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_improvement_proposals_status ON improvement_proposals (status);

        CREATE TABLE IF NOT EXISTS versioned_configurations (
            id TEXT PRIMARY KEY,
            config_key TEXT NOT NULL,
            category TEXT NOT NULL,
            config_value TEXT NOT NULL,
            version INTEGER NOT NULL DEFAULT 1,
            proposal_id TEXT,
            approved_by TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'ACTIVE',
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS model_eval_suites (
            id TEXT PRIMARY KEY,
            suite_name TEXT NOT NULL,
            model_provider TEXT NOT NULL,
            model_version TEXT NOT NULL,
            prompt_version TEXT NOT NULL,
            baseline_version TEXT NOT NULL,
            total_cases INTEGER NOT NULL,
            passed_cases INTEGER NOT NULL,
            failed_cases INTEGER NOT NULL,
            accuracy_score REAL NOT NULL,
            latency_ms REAL NOT NULL,
            regression_detected INTEGER NOT NULL DEFAULT 0,
            evaluation_metrics TEXT NOT NULL DEFAULT '{}',
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS decision_experiments (
            id TEXT PRIMARY KEY,
            experiment_name TEXT NOT NULL,
            strategy_a TEXT NOT NULL,
            strategy_b TEXT NOT NULL,
            traffic_split REAL NOT NULL DEFAULT 0.5,
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            status TEXT NOT NULL DEFAULT 'ACTIVE',
            metrics_a TEXT NOT NULL DEFAULT '{}',
            metrics_b TEXT NOT NULL DEFAULT '{}',
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS offline_feedback_queue (
            id TEXT PRIMARY KEY,
            device_id TEXT NOT NULL,
            incident_id TEXT NOT NULL,
            feedback_payload TEXT NOT NULL,
            sync_status TEXT NOT NULL DEFAULT 'PENDING',
            synced_at TEXT,
            created_at TEXT NOT NULL
        );

        -- Phase 20: Cross-Signal Correlation & Incident Fusion
        CREATE TABLE IF NOT EXISTS signal_correlations (
            id TEXT PRIMARY KEY,
            primary_signal_id TEXT NOT NULL,
            secondary_signal_id TEXT NOT NULL,
            primary_incident_id TEXT,
            secondary_incident_id TEXT,
            correlation_state TEXT NOT NULL DEFAULT 'POSSIBLE_CORRELATION',
            overall_confidence REAL NOT NULL DEFAULT 0.0,
            factor_scores TEXT NOT NULL DEFAULT '[]',
            reasoning TEXT NOT NULL,
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_correlations_state ON signal_correlations (correlation_state);
        CREATE INDEX IF NOT EXISTS ix_correlations_tenant ON signal_correlations (tenant_id);

        CREATE TABLE IF NOT EXISTS fused_incidents (
            id TEXT PRIMARY KEY,
            primary_incident_id TEXT NOT NULL,
            fused_title TEXT NOT NULL,
            fused_description TEXT NOT NULL,
            affected_asset_id TEXT,
            location_id TEXT,
            priority TEXT NOT NULL DEFAULT 'P3',
            status TEXT NOT NULL DEFAULT 'FUSED',
            signal_count INTEGER NOT NULL DEFAULT 1,
            source_channels TEXT NOT NULL DEFAULT '[]',
            source_signals TEXT NOT NULL DEFAULT '[]',
            correlation_confidence REAL NOT NULL DEFAULT 0.0,
            governance_status TEXT NOT NULL DEFAULT 'AUTO_FUSED',
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_fused_incidents_primary ON fused_incidents (primary_incident_id);

        CREATE TABLE IF NOT EXISTS event_clusters (
            id TEXT PRIMARY KEY,
            cluster_name TEXT NOT NULL,
            primary_subsystem TEXT NOT NULL,
            location_id TEXT NOT NULL,
            active_incident_ids TEXT NOT NULL DEFAULT '[]',
            total_signals INTEGER NOT NULL DEFAULT 0,
            source_channels TEXT NOT NULL DEFAULT '[]',
            affected_assets TEXT NOT NULL DEFAULT '[]',
            first_signal_at TEXT NOT NULL,
            last_signal_at TEXT NOT NULL,
            risk_level TEXT NOT NULL DEFAULT 'MEDIUM',
            tenant_id TEXT NOT NULL DEFAULT 'default_org'
        );

        CREATE TABLE IF NOT EXISTS root_cause_hypotheses (
            id TEXT PRIMARY KEY,
            cluster_id TEXT NOT NULL,
            hypothesis_title TEXT NOT NULL,
            rationale TEXT NOT NULL,
            supporting_evidence TEXT NOT NULL DEFAULT '[]',
            confidence_score REAL NOT NULL DEFAULT 0.8,
            recommended_action TEXT NOT NULL,
            requires_independent_verification INTEGER NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS correlation_feedback (
            id TEXT PRIMARY KEY,
            correlation_id TEXT NOT NULL,
            human_decision TEXT NOT NULL,
            reviewed_by TEXT NOT NULL,
            notes TEXT,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS correlation_metrics (
            id TEXT PRIMARY KEY,
            total_correlations_evaluated INTEGER NOT NULL DEFAULT 0,
            total_fused_incidents INTEGER NOT NULL DEFAULT 0,
            correlation_rate REAL NOT NULL DEFAULT 0.0,
            fusion_rate REAL NOT NULL DEFAULT 0.0,
            false_merge_rate REAL NOT NULL DEFAULT 0.0,
            missed_correlation_rate REAL NOT NULL DEFAULT 0.0,
            human_confirmation_rate REAL NOT NULL DEFAULT 0.0,
            human_rejection_rate REAL NOT NULL DEFAULT 0.0,
            avg_signals_per_fused_incident REAL NOT NULL DEFAULT 1.0,
            avg_triage_time_reduction_pct REAL NOT NULL DEFAULT 0.0,
            last_updated_at TEXT NOT NULL
        );

        -- Phase 21: Multi-Team Resolution Orchestration & Work Packages
        CREATE TABLE IF NOT EXISTS resolution_plans (
            id TEXT PRIMARY KEY,
            incident_id TEXT NOT NULL,
            cluster_id TEXT,
            objective TEXT NOT NULL,
            strategy TEXT NOT NULL,
            strategy_rationale TEXT NOT NULL,
            proposed_tasks TEXT NOT NULL DEFAULT '[]',
            dependencies TEXT NOT NULL DEFAULT '[]',
            required_teams TEXT NOT NULL DEFAULT '[]',
            priority TEXT NOT NULL DEFAULT 'P2',
            requires_supervisor_approval INTEGER NOT NULL DEFAULT 1,
            verification_procedure TEXT NOT NULL,
            expected_outcome TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'PROPOSED',
            governance_status TEXT NOT NULL DEFAULT 'PERMITTED',
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_resolution_plans_incident ON resolution_plans (incident_id);
        CREATE INDEX IF NOT EXISTS ix_resolution_plans_tenant ON resolution_plans (tenant_id);

        CREATE TABLE IF NOT EXISTS work_packages (
            id TEXT PRIMARY KEY,
            resolution_plan_id TEXT NOT NULL,
            incident_id TEXT NOT NULL,
            title TEXT NOT NULL,
            description TEXT NOT NULL,
            total_tasks INTEGER NOT NULL DEFAULT 0,
            completed_tasks INTEGER NOT NULL DEFAULT 0,
            blocked_tasks INTEGER NOT NULL DEFAULT 0,
            participating_teams TEXT NOT NULL DEFAULT '[]',
            status TEXT NOT NULL DEFAULT 'PLANNED',
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_work_packages_incident ON work_packages (incident_id);

        CREATE TABLE IF NOT EXISTS planned_tasks (
            id TEXT PRIMARY KEY,
            plan_id TEXT NOT NULL,
            work_package_id TEXT,
            title TEXT NOT NULL,
            description TEXT NOT NULL,
            assigned_team TEXT NOT NULL,
            assigned_user_id TEXT,
            sequence_order INTEGER NOT NULL DEFAULT 1,
            resource_req TEXT NOT NULL DEFAULT '{}',
            dependencies TEXT NOT NULL DEFAULT '[]',
            is_blocked INTEGER NOT NULL DEFAULT 0,
            status TEXT NOT NULL DEFAULT 'PLANNED',
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS task_dependencies (
            id TEXT PRIMARY KEY,
            task_id TEXT NOT NULL,
            depends_on_task_id TEXT NOT NULL,
            dependency_type TEXT NOT NULL DEFAULT 'HARD_PREREQUISITE'
        );

        CREATE TABLE IF NOT EXISTS resolution_plan_reviews (
            id TEXT PRIMARY KEY,
            plan_id TEXT NOT NULL,
            action TEXT NOT NULL,
            reviewed_by TEXT NOT NULL,
            notes TEXT,
            created_at TEXT NOT NULL
        );

        -- Phase 22: Live Asset & Environmental State Intelligence
        CREATE TABLE IF NOT EXISTS operational_states (
            asset_id TEXT PRIMARY KEY,
            location_id TEXT NOT NULL,
            operational_status TEXT NOT NULL DEFAULT 'HEALTHY',
            environmental_conditions TEXT NOT NULL DEFAULT '{}',
            active_anomalies_count INTEGER NOT NULL DEFAULT 0,
            active_incidents_count INTEGER NOT NULL DEFAULT 0,
            open_work_count INTEGER NOT NULL DEFAULT 0,
            risk_level TEXT NOT NULL DEFAULT 'LOW',
            last_observed_at TEXT NOT NULL,
            tenant_id TEXT NOT NULL DEFAULT 'default_org'
        );
        CREATE INDEX IF NOT EXISTS ix_op_states_status ON operational_states (operational_status);
        CREATE INDEX IF NOT EXISTS ix_op_states_tenant ON operational_states (tenant_id);

        CREATE TABLE IF NOT EXISTS telemetry_observations (
            id TEXT PRIMARY KEY,
            sensor_id TEXT NOT NULL,
            asset_id TEXT NOT NULL,
            location_id TEXT NOT NULL,
            metric_name TEXT NOT NULL,
            observed_value REAL NOT NULL,
            unit TEXT NOT NULL,
            is_simulated INTEGER NOT NULL DEFAULT 1,
            sensor_health TEXT NOT NULL DEFAULT 'NORMAL',
            interpretation TEXT NOT NULL DEFAULT 'NORMAL_OBSERVATION',
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            timestamp TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_telemetry_asset ON telemetry_observations (asset_id);
        CREATE INDEX IF NOT EXISTS ix_telemetry_sensor ON telemetry_observations (sensor_id);

        CREATE TABLE IF NOT EXISTS anomaly_reports (
            id TEXT PRIMARY KEY,
            sensor_id TEXT NOT NULL,
            asset_id TEXT NOT NULL,
            metric_name TEXT NOT NULL,
            observed_value REAL NOT NULL,
            expected_min REAL NOT NULL,
            expected_max REAL NOT NULL,
            detection_rule TEXT NOT NULL,
            confidence_score REAL NOT NULL DEFAULT 0.85,
            explanation TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'ACTIVE',
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            timestamp TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_anomalies_asset ON anomaly_reports (asset_id);
        CREATE INDEX IF NOT EXISTS ix_anomalies_status ON anomaly_reports (status);

        CREATE TABLE IF NOT EXISTS operational_baselines (
            id TEXT PRIMARY KEY,
            asset_id TEXT NOT NULL,
            metric_name TEXT NOT NULL,
            expected_min REAL NOT NULL,
            expected_max REAL NOT NULL,
            mean_value REAL NOT NULL,
            std_deviation REAL NOT NULL,
            sample_count INTEGER NOT NULL DEFAULT 100,
            window_days INTEGER NOT NULL DEFAULT 30,
            freshness_timestamp TEXT NOT NULL
        );
        CREATE UNIQUE INDEX IF NOT EXISTS uix_baseline_asset_metric ON operational_baselines (asset_id, metric_name);

        CREATE TABLE IF NOT EXISTS state_transitions (
            id TEXT PRIMARY KEY,
            asset_id TEXT NOT NULL,
            timestamp TEXT NOT NULL,
            event_type TEXT NOT NULL,
            actor TEXT NOT NULL,
            previous_state TEXT NOT NULL,
            new_state TEXT NOT NULL,
            description TEXT NOT NULL,
            metadata TEXT NOT NULL DEFAULT '{}'
        );
        CREATE INDEX IF NOT EXISTS ix_transitions_asset ON state_transitions (asset_id);

        -- Phase 23: Predictive Maintenance & Failure Forecasting
        CREATE TABLE IF NOT EXISTS asset_health_records (
            asset_id TEXT PRIMARY KEY,
            current_health_state TEXT NOT NULL DEFAULT 'HEALTHY',
            contributing_factors TEXT NOT NULL DEFAULT '[]',
            observation_window_days INTEGER NOT NULL DEFAULT 30,
            supporting_evidence TEXT NOT NULL DEFAULT '[]',
            freshness_timestamp TEXT NOT NULL,
            confidence_level TEXT NOT NULL DEFAULT 'MEDIUM_CONFIDENCE',
            tenant_id TEXT NOT NULL DEFAULT 'default_org'
        );
        CREATE INDEX IF NOT EXISTS ix_asset_health_state ON asset_health_records (current_health_state);

        CREATE TABLE IF NOT EXISTS failure_risk_signals (
            id TEXT PRIMARY KEY,
            asset_id TEXT NOT NULL,
            risk_state TEXT NOT NULL DEFAULT 'ELEVATED',
            failure_horizon TEXT NOT NULL DEFAULT 'WATCH',
            potential_issue TEXT NOT NULL,
            recommended_next_step TEXT NOT NULL,
            evidence TEXT NOT NULL DEFAULT '[]',
            confidence_score REAL NOT NULL DEFAULT 0.85,
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_risk_signals_asset ON failure_risk_signals (asset_id);

        CREATE TABLE IF NOT EXISTS predictive_maintenance_recommendations (
            id TEXT PRIMARY KEY,
            asset_id TEXT NOT NULL,
            proposed_action TEXT NOT NULL,
            reasoning TEXT NOT NULL,
            urgency TEXT NOT NULL DEFAULT 'MEDIUM',
            expected_consequence TEXT NOT NULL,
            required_team TEXT NOT NULL,
            required_skill TEXT NOT NULL,
            policy_permissibility TEXT NOT NULL DEFAULT 'PERMITTED',
            confidence_level TEXT NOT NULL DEFAULT 'HIGH_CONFIDENCE',
            status TEXT NOT NULL DEFAULT 'PROPOSED',
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_pred_maint_asset ON predictive_maintenance_recommendations (asset_id);

        CREATE TABLE IF NOT EXISTS maintenance_history_records (
            id TEXT PRIMARY KEY,
            asset_id TEXT NOT NULL,
            maintenance_type TEXT NOT NULL,
            description TEXT NOT NULL,
            performed_by TEXT NOT NULL,
            verification_outcome TEXT NOT NULL,
            completion_timestamp TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_maint_hist_asset ON maintenance_history_records (asset_id);

        CREATE TABLE IF NOT EXISTS maintenance_plans (
            id TEXT PRIMARY KEY,
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            name TEXT NOT NULL,
            planning_window TEXT NOT NULL DEFAULT 'Next 7 Days',
            strategy TEXT NOT NULL DEFAULT 'RISK_FIRST',
            candidate_assets_count INTEGER NOT NULL DEFAULT 0,
            total_estimated_effort_hours REAL NOT NULL DEFAULT 0.0,
            operational_disruption_level TEXT NOT NULL DEFAULT 'MODERATE',
            approval_status TEXT NOT NULL DEFAULT 'PROPOSED',
            policy_compliance_status TEXT NOT NULL DEFAULT 'COMPLIANT',
            provenance_rationale TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_maint_plans_tenant ON maintenance_plans (tenant_id);

        CREATE TABLE IF NOT EXISTS maintenance_queue_items (
            id TEXT PRIMARY KEY,
            asset_id TEXT NOT NULL,
            asset_name TEXT NOT NULL,
            location_id TEXT NOT NULL,
            subsystem TEXT NOT NULL,
            risk_state TEXT NOT NULL DEFAULT 'ELEVATED',
            priority_score REAL NOT NULL DEFAULT 0.0,
            recommended_action TEXT NOT NULL,
            required_team TEXT NOT NULL,
            required_skill TEXT NOT NULL,
            estimated_effort_hours REAL NOT NULL DEFAULT 1.0,
            overdue_days INTEGER NOT NULL DEFAULT 0,
            contributing_evidence TEXT NOT NULL DEFAULT '[]',
            status TEXT NOT NULL DEFAULT 'QUEUED'
        );
        CREATE INDEX IF NOT EXISTS ix_maint_queue_asset ON maintenance_queue_items (asset_id);

        CREATE TABLE IF NOT EXISTS field_evidence_records (
            id TEXT PRIMARY KEY,
            task_id TEXT NOT NULL,
            asset_id TEXT NOT NULL,
            evidence_type TEXT NOT NULL,
            content_or_path TEXT NOT NULL,
            technician_notes TEXT,
            ai_interpretation TEXT,
            integrity_hash TEXT NOT NULL,
            captured_by TEXT NOT NULL,
            timestamp TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_field_evid_task ON field_evidence_records (task_id);

        CREATE TABLE IF NOT EXISTS task_sop_steps (
            task_id TEXT NOT NULL,
            step_number INTEGER NOT NULL,
            title TEXT NOT NULL,
            description TEXT NOT NULL,
            is_mandatory INTEGER NOT NULL DEFAULT 1,
            is_completed INTEGER NOT NULL DEFAULT 0,
            completed_at TEXT,
            completed_by TEXT,
            PRIMARY KEY (task_id, step_number)
        );

        CREATE TABLE IF NOT EXISTS field_deviations (
            id TEXT PRIMARY KEY,
            task_id TEXT NOT NULL,
            asset_id TEXT NOT NULL,
            deviation_type TEXT NOT NULL,
            description TEXT NOT NULL,
            recommended_plan_modification TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'REPORTED',
            reported_by TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_field_dev_task ON field_deviations (task_id);

        CREATE TABLE IF NOT EXISTS verification_records (
            id TEXT PRIMARY KEY,
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            incident_id TEXT NOT NULL,
            work_package_id TEXT NOT NULL,
            task_id TEXT NOT NULL,
            asset_id TEXT NOT NULL,
            verifier_id TEXT NOT NULL,
            verifier_role TEXT NOT NULL DEFAULT 'SUPERVISOR',
            status TEXT NOT NULL DEFAULT 'READY',
            criteria TEXT NOT NULL DEFAULT '[]',
            evidence TEXT NOT NULL DEFAULT '[]',
            decision_rationale TEXT NOT NULL,
            block_reasons TEXT NOT NULL DEFAULT '[]',
            timestamp TEXT NOT NULL,
            provenance TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_verif_rec_inc ON verification_records (incident_id);

        CREATE TABLE IF NOT EXISTS operational_outcomes (
            id TEXT PRIMARY KEY,
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            incident_id TEXT NOT NULL,
            asset_id TEXT NOT NULL,
            intervention_performed TEXT NOT NULL,
            expected_outcome TEXT NOT NULL,
            actual_outcome TEXT NOT NULL,
            outcome_status TEXT NOT NULL DEFAULT 'SUCCESSFUL',
            verification_result TEXT NOT NULL DEFAULT 'PASSED',
            downtime_hours REAL NOT NULL DEFAULT 0.0,
            labor_effort_hours REAL NOT NULL DEFAULT 0.0,
            sla_result TEXT NOT NULL DEFAULT 'SLA_MET',
            recurrence_status TEXT NOT NULL DEFAULT 'NONE',
            asset_state_before TEXT NOT NULL DEFAULT 'DEGRADED',
            asset_state_after TEXT NOT NULL DEFAULT 'HEALTHY',
            follow_up_required INTEGER NOT NULL DEFAULT 0,
            preventive_recommendation_generated TEXT,
            evidence_refs TEXT NOT NULL DEFAULT '[]',
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_op_outcomes_inc ON operational_outcomes (incident_id);

        CREATE TABLE IF NOT EXISTS closure_decisions (
            id TEXT PRIMARY KEY,
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            incident_id TEXT NOT NULL,
            decision_type TEXT NOT NULL,
            decision_maker_id TEXT NOT NULL,
            decision_maker_role TEXT NOT NULL DEFAULT 'SUPERVISOR',
            rationale TEXT NOT NULL,
            policy_compliance_status TEXT NOT NULL DEFAULT 'COMPLIANT_POL201',
            timestamp TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_closure_dec_inc ON closure_decisions (incident_id);

        CREATE TABLE IF NOT EXISTS rework_requests (
            id TEXT PRIMARY KEY,
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            incident_id TEXT NOT NULL,
            requested_by TEXT NOT NULL,
            reason TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'PENDING_REWORK',
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS recurrence_links (
            id TEXT PRIMARY KEY,
            previous_incident_id TEXT NOT NULL,
            new_incident_id TEXT NOT NULL,
            asset_id TEXT NOT NULL,
            time_delta_hours REAL NOT NULL,
            similarity_score REAL NOT NULL,
            evidence_summary TEXT NOT NULL,
            detected_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_recurrence_prev ON recurrence_links (previous_incident_id);

        CREATE TABLE IF NOT EXISTS user_sessions (
            token TEXT PRIMARY KEY,
            user_id TEXT NOT NULL,
            role TEXT NOT NULL,
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            expires_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_sessions_user ON user_sessions (user_id);

        CREATE TABLE IF NOT EXISTS notifications (
            id TEXT PRIMARY KEY,
            recipient_user_id TEXT NOT NULL,
            title TEXT NOT NULL,
            message TEXT NOT NULL,
            notification_type TEXT NOT NULL,
            reference_entity_type TEXT NOT NULL,
            reference_entity_id TEXT NOT NULL,
            is_read INTEGER NOT NULL DEFAULT 0,
            channel TEXT NOT NULL DEFAULT 'IN_APP',
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_notif_recipient ON notifications (recipient_user_id);

        CREATE TABLE IF NOT EXISTS operational_events (
            id TEXT PRIMARY KEY,
            event_type TEXT NOT NULL,
            actor_id TEXT NOT NULL,
            actor_name TEXT NOT NULL,
            actor_role TEXT NOT NULL,
            entity_type TEXT NOT NULL,
            entity_id TEXT NOT NULL,
            summary TEXT NOT NULL,
            details TEXT NOT NULL DEFAULT '{}',
            tenant_id TEXT NOT NULL DEFAULT 'default_org',
            timestamp TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_op_events_entity ON operational_events (entity_id);

        CREATE TABLE IF NOT EXISTS equipment_integrations (
            equipment_id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            integration_state TEXT NOT NULL DEFAULT 'NOT_CONNECTED',
            is_physical_confirmation_required INTEGER NOT NULL DEFAULT 1,
            last_telemetry_timestamp TEXT
        );
        "#,
    )
    .execute(pool)
    .await?;

    Ok(())
}









