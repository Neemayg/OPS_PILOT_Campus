pub mod handlers;

use crate::config::Config;
use crate::db::DbPool;
use axum::{
    routing::{get, post},
    Extension, Router,
};
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

pub fn create_router(pool: DbPool, config: Arc<Config>) -> Router {
    // Any origin (the PWA may be served from Vercel, localhost or a tunnel).
    // `allow_private_network` answers Chrome's Private Network Access
    // preflight so a public site can call a backend on localhost.
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any)
        .allow_private_network(true);

    let state = (pool.clone(), config.clone());

    Router::new()
        .route("/health", get(handlers::health::health_check))
        .route("/api/v1/health", get(handlers::health::health_check))
        .route("/api/v1/health/live", get(handlers::health::liveness_check))
        .route("/api/v1/health/ready", get(handlers::health::readiness_check))
        .route("/api/v1/readiness", get(handlers::health::readiness_check))
        .route("/api/v1/hierarchy/locations", get(handlers::admin::list_campus_locations))
        .route("/api/v1/admin/integrations", get(handlers::admin::get_integration_control_center))
        .route("/api/v1/admin/audit", get(handlers::admin::get_audit_log_viewer))
        .route("/api/v1/admin/reports", get(handlers::admin::get_operational_reports))
        .route("/api/v1/admin/onboarding-status", get(handlers::admin::get_college_onboarding_status))
        .route("/api/v1/users/provision", post(handlers::admin::provision_user))
        .route("/api/v1/users/:id/status", post(handlers::admin::update_user_status))
        .route("/api/v1/organizations", get(handlers::organization::list_organizations))
        .route(
            "/api/v1/ingest/webhook",
            post(handlers::ingest::ingest_webhook),
        )
        .route(
            "/api/v1/ingest/email",
            post(handlers::ingest::ingest_email),
        )
        .route(
            "/api/v1/ingest/whatsapp",
            get(handlers::ingest::verify_whatsapp_webhook).post(handlers::ingest::ingest_whatsapp_webhook),
        )
        .route(
            "/api/v1/ingest/signals",
            get(handlers::ingest::list_signals),
        )
        .route(
            "/api/v1/metrics/intake",
            get(handlers::ingest::get_intake_metrics),
        )
        .route(
            "/api/v1/incidents",
            post(handlers::incidents::create_incident).get(handlers::incidents::list_incidents),
        )
        .route(
            "/api/v1/incidents/:id",
            get(handlers::incidents::get_incident),
        )
        .route(
            "/api/v1/incidents/:id/understand",
            post(handlers::understanding::understand_incident)
                .get(handlers::understanding::get_understanding),
        )
        .route(
            "/api/v1/incidents/:id/context",
            post(handlers::context::build_context).get(handlers::context::get_context),
        )
        .route(
            "/api/v1/incidents/:id/decision",
            post(handlers::decision::evaluate_decision).get(handlers::decision::get_decision),
        )
        .route(
            "/api/v1/incidents/:id/policy-evaluation",
            post(handlers::policy::evaluate_policy).get(handlers::policy::get_policy_evaluation),
        )
        .route(
            "/api/v1/incidents/:id/task",
            post(handlers::task::create_task),
        )
        .route("/api/v1/tasks", get(handlers::task::list_tasks))
        .route("/api/v1/tasks/:id", get(handlers::task::get_task))
        .route(
            "/api/v1/tasks/:id/approve",
            post(handlers::task::approve_task),
        )
        .route(
            "/api/v1/tasks/:id/assign",
            post(handlers::task::assign_task),
        )
        .route("/api/v1/tasks/:id/accept", post(handlers::task::accept_task))
        .route("/api/v1/tasks/:id/start", post(handlers::task::start_task))
        .route(
            "/api/v1/tasks/:id/complete",
            post(handlers::task::complete_task),
        )
        .route(
            "/api/v1/tasks/:id/evidence",
            post(handlers::evidence::upload_evidence).get(handlers::evidence::list_task_evidence),
        )
        .route(
            "/api/v1/evidence/:id",
            get(handlers::evidence::get_evidence),
        )
        .route(
            "/api/v1/tasks/:id/verification",
            post(handlers::verification::evaluate_verification)
                .get(handlers::verification::evaluate_verification),
        )
        .route(
            "/api/v1/tasks/:id/verify",
            post(handlers::verification::verify_task_approval),
        )
        .route(
            "/api/v1/tasks/:id/rework",
            post(handlers::verification::request_rework),
        )
        .route(
            "/api/v1/incidents/:id/replay",
            get(handlers::memory::get_incident_replay),
        )
        .route(
            "/api/v1/incidents/:id/outcome",
            get(handlers::memory::get_incident_outcome),
        )
        .route(
            "/api/v1/tasks/:id/outcome",
            get(handlers::memory::get_task_outcome),
        )
        .route(
            "/api/v1/metrics/operations",
            get(handlers::metrics::get_operations_metrics),
        )
        .route(
            "/api/v1/memory/asset/:id",
            get(handlers::memory::get_asset_history),
        )
        .route(
            "/api/v1/memory/location/:id",
            get(handlers::memory::get_location_history),
        )
        .route(
            "/api/v1/memory/technician/:id",
            get(handlers::memory::get_technician_history),
        )
        .route(
            "/api/v1/memory/recurrence/:incident_id",
            get(handlers::memory::get_recurrence_info),
        )
        .route(
            "/api/v1/predictive/command-center",
            get(handlers::predictive::get_command_center_overview),
        )
        .route(
            "/api/v1/predictive/recurrence",
            get(handlers::predictive::get_recurrence_patterns),
        )
        .route(
            "/api/v1/predictive/asset-risk",
            get(handlers::predictive::get_asset_risk_signals),
        )
        .route(
            "/api/v1/predictive/hotspots",
            get(handlers::predictive::get_operational_hotspots),
        )
        .route(
            "/api/v1/predictive/sla-risk",
            get(handlers::predictive::get_sla_risk_alerts),
        )
        .route(
            "/api/v1/predictive/workload",
            get(handlers::predictive::get_workload_context),
        )
        .route(
            "/api/v1/predictive/recommendations",
            get(handlers::predictive::get_proactive_recommendations),
        )
        .route(
            "/api/v1/predictive/recommendations/:id/accept",
            post(handlers::predictive::accept_recommendation),
        )
        .route(
            "/api/v1/predictive/recommendations/:id/dismiss",
            post(handlers::predictive::dismiss_recommendation),
        )
        .route(
            "/api/v1/predictive/evaluation",
            get(handlers::predictive::get_predictive_evaluation),
        )
        .route(
            "/api/v1/automation/overview",
            get(handlers::automation::get_automation_overview),
        )
        .route(
            "/api/v1/automation/rules",
            get(handlers::automation::get_automation_rules),
        )
        .route(
            "/api/v1/automation/executions",
            get(handlers::automation::get_automation_executions),
        )
        .route(
            "/api/v1/automation/execute",
            post(handlers::automation::execute_recommendation),
        )
        .route(
            "/api/v1/automation/executions/:id/approve",
            post(handlers::automation::approve_execution),
        )
        .route(
            "/api/v1/automation/executions/:id/dismiss",
            post(handlers::automation::dismiss_execution),
        )
        .route(
            "/api/v1/automation/memory",
            get(handlers::automation::get_institutional_memories),
        )
        .route("/api/v1/users", get(handlers::user::list_users))
        .route("/api/v1/users/:id", get(handlers::user::get_user))
        .route("/api/v1/stream", get(handlers::stream::stream_events))
        .route("/api/v1/demo/reset", post(handlers::demo::reset_demo_data))
        // Phase 18 — Decision Intelligence & Operational Optimization
        .route(
            "/api/v1/decision/overview",
            get(handlers::decision_intelligence::get_decision_overview),
        )
        .route(
            "/api/v1/decision/context/:incident_id",
            get(handlers::decision_intelligence::get_decision_context),
        )
        .route(
            "/api/v1/decision/routing",
            get(handlers::decision_intelligence::list_routing_recommendations),
        )
        .route(
            "/api/v1/decision/routing/:incident_id",
            post(handlers::decision_intelligence::recommend_routing),
        )
        .route(
            "/api/v1/decision/routing/:rec_id/decide",
            post(handlers::decision_intelligence::record_routing_decision),
        )
        .route(
            "/api/v1/decision/sla-dispatch/:incident_id",
            post(handlers::decision_intelligence::recommend_sla_dispatch),
        )
        .route(
            "/api/v1/decision/sla-dispatch",
            get(handlers::decision_intelligence::list_sla_dispatch_recommendations),
        )
        .route(
            "/api/v1/decision/what-if/:incident_id",
            post(handlers::decision_intelligence::run_what_if),
        )
        .route(
            "/api/v1/decision/workload",
            get(handlers::decision_intelligence::get_workload_snapshot),
        )
        .route(
            "/api/v1/decision/feedback",
            get(handlers::decision_intelligence::list_decision_feedback),
        )
        // Phase 19 — Operational Learning & Continuous Improvement
        .route(
            "/api/v1/learning/overview",
            get(handlers::learning::get_learning_overview),
        )
        .route(
            "/api/v1/learning/feedback",
            post(handlers::learning::submit_feedback),
        )
        .route(
            "/api/v1/learning/journey/:incident_id",
            get(handlers::learning::get_decision_journey),
        )
        .route(
            "/api/v1/learning/quality",
            get(handlers::learning::list_quality_metrics),
        )
        .route(
            "/api/v1/learning/signals",
            get(handlers::learning::list_learning_signals),
        )
        .route(
            "/api/v1/learning/proposals",
            get(handlers::learning::list_proposals).post(handlers::learning::create_proposal),
        )
        .route(
            "/api/v1/learning/proposals/:id/review",
            post(handlers::learning::review_proposal),
        )
        .route(
            "/api/v1/learning/configurations",
            get(handlers::learning::list_configurations),
        )
        .route(
            "/api/v1/learning/configurations/:id/rollback",
            post(handlers::learning::rollback_configuration),
        )
        .route(
            "/api/v1/learning/model-eval/run",
            post(handlers::learning::run_model_eval),
        )
        .route(
            "/api/v1/learning/experiments",
            get(handlers::learning::list_experiments).post(handlers::learning::create_experiment),
        )
        .route(
            "/api/v1/learning/offline-sync",
            post(handlers::learning::sync_offline_feedback),
        )
        // Phase 20 — Cross-Signal Correlation & Incident Fusion
        .route(
            "/api/v1/correlation/overview",
            get(handlers::correlation::get_correlation_overview),
        )
        .route(
            "/api/v1/correlation/evaluate",
            post(handlers::correlation::evaluate_correlation),
        )
        .route(
            "/api/v1/correlation/fuse",
            post(handlers::correlation::fuse_incidents),
        )
        .route(
            "/api/v1/correlation/review",
            post(handlers::correlation::review_fusion_proposal),
        )
        .route(
            "/api/v1/correlation/clusters",
            get(handlers::correlation::list_event_clusters),
        )
        .route(
            "/api/v1/correlation/clusters/:id/hypothesis",
            post(handlers::correlation::propose_root_cause),
        )
        .route(
            "/api/v1/correlation/timeline/:incident_id",
            get(handlers::correlation::get_correlation_timeline),
        )
        .route(
            "/api/v1/correlation/what-if",
            post(handlers::correlation::run_what_if_correlation),
        )
        .route(
            "/api/v1/correlation/metrics",
            get(handlers::correlation::get_correlation_metrics),
        )
        // Phase 21 — Multi-Team Resolution Orchestration & Work Packages
        .route(
            "/api/v1/orchestration/overview",
            get(handlers::orchestration::get_orchestration_overview),
        )
        .route(
            "/api/v1/orchestration/plans/propose",
            post(handlers::orchestration::propose_plan),
        )
        .route(
            "/api/v1/orchestration/plans/review",
            post(handlers::orchestration::review_plan),
        )
        .route(
            "/api/v1/orchestration/plans/:id/execute",
            post(handlers::orchestration::execute_plan),
        )
        .route(
            "/api/v1/orchestration/work-packages",
            get(handlers::orchestration::list_work_packages),
        )
        .route(
            "/api/v1/orchestration/what-if-plan",
            post(handlers::orchestration::run_what_if_plan),
        )
        // Phase 22 — Live Asset & Environmental State Intelligence
        .route(
            "/api/v1/state/overview",
            get(handlers::state_intelligence::get_state_overview),
        )
        .route(
            "/api/v1/state/telemetry",
            post(handlers::state_intelligence::ingest_telemetry),
        )
        .route(
            "/api/v1/state/assets/:id",
            get(handlers::state_intelligence::get_asset_digital_state),
        )
        .route(
            "/api/v1/state/assets/:id/timeline",
            get(handlers::state_intelligence::get_state_timeline),
        )
        .route(
            "/api/v1/state/what-if-simulation",
            post(handlers::state_intelligence::run_what_if_simulation),
        )
        // Phase 23 — Predictive Maintenance & Failure Forecasting
        .route(
            "/api/v1/predictive-maintenance/overview",
            get(handlers::predictive_maintenance::get_predictive_overview),
        )
        .route(
            "/api/v1/predictive-maintenance/health/:asset_id",
            get(handlers::predictive_maintenance::get_asset_health),
        )
        .route(
            "/api/v1/predictive-maintenance/trend/:asset_id/:metric",
            get(handlers::predictive_maintenance::analyze_telemetry_trend),
        )
        .route(
            "/api/v1/predictive-maintenance/risk-signal/:asset_id",
            get(handlers::predictive_maintenance::evaluate_failure_risk_signal),
        )
        .route(
            "/api/v1/predictive-maintenance/recommendation/:asset_id",
            post(handlers::predictive_maintenance::generate_governed_recommendation),
        )
        .route(
            "/api/v1/predictive-maintenance/history/:asset_id",
            get(handlers::predictive_maintenance::get_maintenance_history),
        )
        .route(
            "/api/v1/predictive-maintenance/history",
            post(handlers::predictive_maintenance::record_maintenance_history),
        )
        .route(
            "/api/v1/predictive-maintenance/what-if/:asset_id",
            post(handlers::predictive_maintenance::run_what_if_maintenance_simulation),
        )
        // Phase 24 — Preventive Maintenance Planning & Fleet Optimization
        .route(
            "/api/v1/fleet-planning/overview",
            get(handlers::fleet_planning::get_preventive_planning_overview),
        )
        .route(
            "/api/v1/fleet-planning/portfolio",
            get(handlers::fleet_planning::get_fleet_portfolio),
        )
        .route(
            "/api/v1/fleet-planning/queue",
            get(handlers::fleet_planning::get_maintenance_priority_queue),
        )
        .route(
            "/api/v1/fleet-planning/location-batches",
            get(handlers::fleet_planning::get_location_batch_opportunities),
        )
        .route(
            "/api/v1/fleet-planning/plans/propose",
            post(handlers::fleet_planning::propose_maintenance_plan),
        )
        .route(
            "/api/v1/fleet-planning/plans/review",
            post(handlers::fleet_planning::review_maintenance_plan),
        )
        .route(
            "/api/v1/fleet-planning/what-if",
            post(handlers::fleet_planning::run_plan_what_if_simulation),
        )
        // Phase 25 — Field Execution Intelligence & Technician Copilot
        .route(
            "/api/v1/field/overview",
            get(handlers::field_execution::get_field_execution_overview),
        )
        .route(
            "/api/v1/field/context/:task_id",
            get(handlers::field_execution::get_task_context_pack),
        )
        .route(
            "/api/v1/field/sop-step",
            post(handlers::field_execution::update_sop_step_status),
        )
        .route(
            "/api/v1/field/evidence",
            post(handlers::field_execution::submit_field_evidence),
        )
        .route(
            "/api/v1/field/copilot",
            post(handlers::field_execution::query_field_copilot),
        )
        .route(
            "/api/v1/field/deviation",
            post(handlers::field_execution::report_field_deviation),
        )
        .route(
            "/api/v1/field/deviation/review",
            post(handlers::field_execution::review_field_deviation),
        )
        .route(
            "/api/v1/field/verification-readiness/:task_id",
            get(handlers::field_execution::check_verification_readiness),
        )
        // Phase 26 — Outcome Verification & Operational Closure
        .route(
            "/api/v1/outcome/overview",
            get(handlers::outcome_verification::get_outcome_overview),
        )
        .route(
            "/api/v1/outcome/incidents/:id/verification",
            get(handlers::outcome_verification::check_verification_readiness),
        )
        .route(
            "/api/v1/outcome/verify",
            post(handlers::outcome_verification::evaluate_verification),
        )
        .route(
            "/api/v1/outcome/:id/approve",
            post(handlers::outcome_verification::close_incident),
        )
        .route(
            "/api/v1/outcome/:id/reject",
            post(handlers::outcome_verification::reject_closure),
        )
        .route(
            "/api/v1/outcome/:id/rework",
            post(handlers::outcome_verification::request_rework),
        )
        .route(
            "/api/v1/outcome/:id/close",
            post(handlers::outcome_verification::close_incident),
        )
        .route(
            "/api/v1/outcome/:id/reopen",
            post(handlers::outcome_verification::reopen_incident),
        )
        .route(
            "/api/v1/outcome/incidents/:id/timeline",
            get(handlers::outcome_verification::get_incident_verification_timeline),
        )
        .route(
            "/api/v1/outcome/assets/:id/history",
            get(handlers::outcome_verification::get_asset_outcome_history),
        )
        .route(
            "/api/v1/outcome/what-if-closure",
            post(handlers::outcome_verification::run_what_if_closure),
        )
        // Phase 27 — Real-World Role-Based Operational Workflow & End-to-End Execution
        .route(
            "/api/v1/auth/me",
            get(handlers::auth::get_current_user),
        )
        .route(
            "/api/v1/auth/login",
            post(handlers::auth::login),
        )
        .route(
            "/api/v1/auth/register",
            post(handlers::auth::register),
        )
        .route(
            "/api/v1/auth/role-verify",
            post(handlers::auth::verify_role_pin),
        )
        .route(
            "/api/v1/auth/logout",
            post(handlers::auth::logout),
        )
        .route(
            "/api/v1/notifications",
            get(handlers::notifications::list_notifications),
        )
        .route(
            "/api/v1/notifications/:id/read",
            post(handlers::notifications::mark_read),
        )
        .route(
            "/api/v1/notifications/read-all",
            post(handlers::notifications::mark_all_read),
        )
        .route(
            "/api/v1/operational-events/:entity_id/timeline",
            get(handlers::operational_events::get_entity_timeline),
        )
        .route(
            "/api/v1/equipment/:id/status",
            get(handlers::operational_events::get_equipment_integration),
        )
        // End-to-end role lifecycle: intake -> dispatch -> field -> verify -> learn
        .route("/api/v1/intake/analyze-image", post(handlers::lifecycle::analyze_image))
        .route("/api/v1/intake/transcribe", post(handlers::lifecycle::transcribe))
        .route("/api/v1/intake/report", post(handlers::lifecycle::submit_report))
        .route("/api/v1/operations/board", get(handlers::lifecycle::operations_board))
        .route("/api/v1/technicians", get(handlers::lifecycle::list_technicians))
        .route("/api/v1/dispatch/:incident_id", post(handlers::lifecycle::dispatch_incident))
        .route("/api/v1/technician/jobs", get(handlers::lifecycle::technician_jobs))
        .route("/api/v1/reporter/incidents", get(handlers::lifecycle::reporter_incidents))
        .route("/api/v1/learning/insights", get(handlers::lifecycle::learning_insights))
        .route("/api/v1/ai/decisions", get(handlers::lifecycle::ai_decisions))
        .route("/api/v1/ai/decisions/:id/override", post(handlers::lifecycle::override_ai_decision))
        .route("/api/v1/admin/incidents", get(handlers::lifecycle::admin_list_incidents))
        .route("/api/v1/admin/incidents/delete", post(handlers::lifecycle::admin_delete_incidents))
        .route("/api/v1/files/attachment/:id", get(handlers::lifecycle::attachment_file))
        .route("/api/v1/files/evidence/:id", get(handlers::lifecycle::evidence_file))
        .layer(axum::extract::DefaultBodyLimit::max(16 * 1024 * 1024))
        .layer(Extension(config))
        .layer(Extension(pool))




        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

