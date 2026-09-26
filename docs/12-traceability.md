# OpsPilot — Requirements Traceability Matrix

## Slice A, B, C, D, E, F, G, H & I Traceability Matrix (Rust Core Backend & Rust CLI)

| Requirement | API Endpoint / Interface | Domain Service / Module | Database Model / Component | Automated Test | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **REQ-CORE-01**: Rust Core Authoritative Monolith | `GET /health` | `src/main.rs` & `src/http/` | Tokio + Axum + SQLx (`services/api`) | `test_health_check` | **VERIFIED** |
| **REQ-INC-01**: Natural language signal submission | `POST /api/v1/incidents` | `http/handlers/incidents.rs` | `incidents` table (`raw_signal`) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-INC-02**: Initial state enforcement (`reported`) | `POST /api/v1/incidents` | `http/handlers/incidents.rs` | `incidents` table (`status`) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-INC-03**: Atomic incident creation audit logging | `POST /api/v1/incidents` | `audit/mod.rs` | `audit_events` table (`INCIDENT_CREATED`) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-INC-04**: Incident retrieval by unique ID | `GET /api/v1/incidents/{id}` | `http/handlers/incidents.rs` | `incidents` table (`id`) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-INC-05**: Paginated incident collection list | `GET /api/v1/incidents` | `http/handlers/incidents.rs` | `incidents` table (`created_at DESC`) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-AI-01**: Gemini Multilingual Signal Understanding | `POST /api/v1/incidents/{id}/understand` | `ai/gemini.rs` | `GeminiCapacityPool` | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-AI-02**: Configurable Gemini Model Identifier | `POST /api/v1/incidents/{id}/understand` | `config.rs` | `config.gemini_model` (`gemini-2.0-flash`) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-AI-03**: Persisted AI Understanding Storage | `POST /api/v1/incidents/{id}/understand` | `http/handlers/understanding.rs` | `incident_understandings` table | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-AI-04**: Atomic Understanding Audit Trail | `POST /api/v1/incidents/{id}/understand` | `audit/mod.rs` | `audit_events` table (`INCIDENT_UNDERSTOOD`) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-CTX-01**: OKF v1 Knowledge Base Registry & Validation | N/A | `knowledge/okf.rs` | `knowledge/okf/` | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-CTX-02**: Deterministic Entity Resolution | N/A | `knowledge/resolver.rs` | Alias index & Location Constraints | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-CTX-03**: Evidence-Backed Operational Context Assembly | `POST /api/v1/incidents/{id}/context` | `knowledge/context_builder.rs` | `ContextBuilder.build_context_bundle` | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-CTX-04**: Persisted Context Bundle Storage | `POST /api/v1/incidents/{id}/context` | `http/handlers/context.rs` | `incident_contexts` table | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-CTX-05**: Atomic Context Assembly Audit Trail | `POST /api/v1/incidents/{id}/context` | `audit/mod.rs` | `audit_events` table (`CONTEXT_ASSEMBLED`) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-DEC-01**: Laya Decision Input State Builder | N/A | `http/handlers/decision.rs` | `LayaClient` / `services/laya` | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-DEC-02**: Typed Operational Decision Primitives | `POST /api/v1/incidents/{id}/decision` | `ai/laya.rs` | `RecommendationPayload` | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-DEC-03**: Persisted Decision Recommendation Storage | `POST /api/v1/incidents/{id}/decision` | `http/handlers/decision.rs` | `incident_decisions` table | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-DEC-04**: Prerequisite Enforcement & Missing Context Check | `POST /api/v1/incidents/{id}/decision` | `http/handlers/decision.rs` | Prerequisite Validation (422 Error) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-DEC-05**: Atomic Decision Generation Audit Trail | `POST /api/v1/incidents/{id}/decision` | `audit/mod.rs` | `audit_events` table (`DECISION_GENERATED`) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-POL-01**: Pure Deterministic Policy Evaluator | N/A | `policy/evaluator.rs` | `PolicyEvaluator` | `policy_tests.rs` | **VERIFIED** |
| **REQ-POL-02**: Precedence Hierarchy & Conflict Resolution | N/A | `policy/evaluator.rs` | Precedence Tiers 1-7 | `policy_tests.rs` | **VERIFIED** |
| **REQ-POL-03**: Machine-Readable Rule Trace Generation | `POST /api/v1/incidents/{id}/policy-evaluation` | `domain/policy.rs` | `RuleTraceItem` | `test_slice_e_http_endpoints_and_prerequisites` | **VERIFIED** |
| **REQ-POL-04**: Persisted Policy Evaluation Storage | `POST /api/v1/incidents/{id}/policy-evaluation` | `http/handlers/policy.rs` | `incident_policy_evaluations` table | `test_slice_e_http_endpoints_and_prerequisites` | **VERIFIED** |
| **REQ-POL-05**: Atomic Policy Audit Trail | `POST /api/v1/incidents/{id}/policy-evaluation` | `audit/mod.rs` | `audit_events` table (`POLICY_EVALUATED`) | `test_slice_e_http_endpoints_and_prerequisites` | **VERIFIED** |
| **REQ-WRK-01**: Policy-Gated Task Creation | `POST /api/v1/incidents/{id}/task` | `workflow/task_service.rs` | `tasks` table | `test_slice_f_full_e2e_workflow` | **VERIFIED** |
| **REQ-WRK-02**: Human Approval Workflow | `POST /api/v1/tasks/{id}/approve` | `workflow/task_service.rs` | `task_approvals` table | `test_invariant_14_unauthorized_actor_cannot_approve_task` | **VERIFIED** |
| **REQ-WRK-03**: Deterministic Technician Assignment | `POST /api/v1/tasks/{id}/assign` | `workflow/task_service.rs` | `task_notifications` table | `test_no_eligible_assignee_validation` | **VERIFIED** |
| **REQ-WRK-04**: Task Lifecycle Execution (Start/Complete) | `POST /api/v1/tasks/{id}/start`, `/complete` | `workflow/task_service.rs` | `tasks` table (`status`) | `test_invariant_16_no_skipping_lifecycle_states` | **VERIFIED** |
| **REQ-WRK-05**: Full Traceability & Atomic Audit Logging | `GET /api/v1/tasks/{id}` | `audit/mod.rs` | `audit_events` (`TASK_CREATED`, `ASSIGNED`, etc.) | `test_slice_f_full_e2e_workflow` | **VERIFIED** |
| **REQ-EV-01**: Immutable Evidence Submission & File Storage | `POST /api/v1/tasks/{id}/evidence` | `storage/local.rs` | `evidence` table | `test_slice_g_full_verification_and_resolution_flow` | **VERIFIED** |
| **REQ-EV-02**: Gemini Multimodal Evidence Analysis | `POST /api/v1/tasks/{id}/evidence` | `ai/gemini_evidence.rs` | `evidence_analyses` table | `test_slice_g_full_verification_and_resolution_flow` | **VERIFIED** |
| **REQ-EV-03**: Deterministic Verification Engine Evaluation | `POST /api/v1/tasks/{id}/verification` | `verification/engine.rs` | `verifications` table | `test_contradictory_evidence_rework_flow` | **VERIFIED** |
| **REQ-EV-04**: Rework Request Path | `POST /api/v1/tasks/{id}/rework` | `workflow/verification_service.rs` | `verifications` table | `test_contradictory_evidence_rework_flow` | **VERIFIED** |
| **REQ-EV-05**: Incident Resolution Gate (Supervisor Signoff) | `POST /api/v1/tasks/{id}/verify` | `workflow/verification_service.rs` | `incidents` table (`status = resolved`) | `test_slice_g_full_verification_and_resolution_flow` | **VERIFIED** |
| **REQ-MEM-01**: Canonical Verified Outcome Persistence | `POST /api/v1/tasks/{id}/verify` | `workflow/outcome_service.rs` | `outcomes` table (`OUTCOME_RECORDED`) | `test_invariants_21_to_30_and_slice_h_e2e_flow` | **VERIFIED** |
| **REQ-MEM-02**: Deterministic Audit Replay Engine | `GET /api/v1/incidents/{id}/replay` | `workflow/replay_service.rs` | `audit_events` table (Read-only timeline) | `test_invariants_21_to_30_and_slice_h_e2e_flow` | **VERIFIED** |
| **REQ-MEM-03**: Operational Memory Views (Asset/Location) | `GET /api/v1/memory/asset/{id}`, `/location/{id}` | `workflow/memory_service.rs` | `incidents`, `tasks`, `verifications`, `outcomes` | `test_invariants_21_to_30_and_slice_h_e2e_flow` | **VERIFIED** |
| **REQ-MEM-04**: Operational Metrics Foundation | `GET /api/v1/metrics/operations` | `workflow/metrics_service.rs` | Timestamps & Outcome history (MTTR, FTR, etc.) | `test_invariants_21_to_30_and_slice_h_e2e_flow` | **VERIFIED** |
| **REQ-CLI-01**: Pure Control Plane API Client Layer | HTTP APIs (`services/api`) | `tools/cli/src/api/client.rs` | `ApiClient` HTTP Client (Zero DB/AI logic) | `test_cli_full_end_to_end_and_commands` | **VERIFIED** |
| **REQ-CLI-02**: Visual Terminal & Raw `--json` Formatting | CLI Stdout Presentation | `tools/cli/src/output/formatter.rs` | Dual-mode terminal presenter | `test_cli_full_end_to_end_and_commands` | **VERIFIED** |
| **REQ-CLI-03**: Full Command Tree Execution | `opspilot <command>` | `tools/cli/src/commands/` | `clap` command hierarchy | `test_cli_full_end_to_end_and_commands` | **VERIFIED** |
| **REQ-CLI-04**: Backend Error Mapping to Terminal | HTTP Error Responses | `tools/cli/src/api/client.rs` | `handle_error` (404, 403, 409, 422, 503) | `test_cli_error_handling_mappings` | **VERIFIED** |
| **REQ-CLI-05**: Automated Demo Flow Execution | `opspilot demo` | `tools/cli/src/commands/demo.rs` | 13-Step Automated End-to-End Chain | `test_cli_full_end_to_end_and_commands` | **VERIFIED** |

---

> **Note**: Implementation completion is verified against internal software automated tests. Customer/field validation occurs separately during CampusOps trial runs.

---

> **Note**: Implementation completion is verified against internal software automated tests. Customer/field validation occurs separately during CampusOps trial runs.
