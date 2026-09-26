# OpsPilot — Audit Event Coverage & Lifecycle Reconciliation Matrix

## Overview
This document proves complete audit event coverage across all 18 canonical workflow lifecycle steps. Every state-changing operational action in `services/api` logs an immutable, transactionally atomic audit event to the `audit_events` database table.

The audit events include the `incident_id` in their `details` payload, allowing `AuditReplayService` (`GET /api/v1/incidents/{id}/replay`) to reconstruct the complete chronological lifecycle trajectory with zero missing events.

---

## Audit Event Coverage Matrix

| Workflow Action | Expected Audit Event | Backend Trigger Location | Replay Trace Match | Test Verification |
| :--- | :--- | :--- | :--- | :--- |
| **Incident Signal Submission** | `INCIDENT_CREATED` | `http/handlers/incidents.rs` | `resource_type: incident` | `test_slice_a_b_c_d_full_flow` |
| **Gemini Signal Understanding** | `INCIDENT_UNDERSTOOD` | `http/handlers/understanding.rs` | `details.incident_id` | `test_slice_a_b_c_d_full_flow` |
| **OKF Context Assembly** | `CONTEXT_ASSEMBLED` | `http/handlers/context.rs` | `details.incident_id` | `test_slice_a_b_c_d_full_flow` |
| **Laya Decision Generation** | `DECISION_GENERATED` | `http/handlers/decision.rs` | `details.incident_id` | `test_slice_a_b_c_d_full_flow` |
| **Policy Engine Evaluation** | `POLICY_EVALUATED` | `http/handlers/policy.rs` | `details.incident_id` | `test_slice_e_http_endpoints` |
| **Task Creation** | `TASK_CREATED` | `workflow/task_service.rs` | `details.incident_id` | `test_slice_f_full_e2e_workflow` |
| **Supervisor Task Approval** | `TASK_APPROVED` | `workflow/task_service.rs` | `details.incident_id` | `test_invariant_14` |
| **Technician Assignment** | `TASK_ASSIGNED` | `workflow/task_service.rs` | `details.incident_id` | `test_no_eligible_assignee` |
| **Assignment Notification** | `TASK_NOTIFICATION_RECORDED` | `workflow/task_service.rs` | `details.incident_id` | `test_slice_f_full_e2e_workflow` |
| **Task Work Started** | `TASK_STARTED` | `workflow/task_service.rs` | `details.incident_id` | `test_invariant_16` |
| **Task Work Completed** | `TASK_COMPLETED` | `workflow/task_service.rs` | `details.incident_id` | `test_slice_f_full_e2e_workflow` |
| **Field Evidence Upload** | `EVIDENCE_SUBMITTED` | `workflow/verification_service.rs` | `details.incident_id` | `test_slice_g_full_verification` |
| **Gemini Evidence Analysis** | `EVIDENCE_ANALYZED` | `workflow/verification_service.rs` | `details.incident_id` | `test_slice_g_full_verification` |
| **Verification Evaluation** | `VERIFICATION_EVALUATED` | `workflow/verification_service.rs` | `details.incident_id` | `test_contradictory_evidence` |
| **Verification Signoff** | `VERIFICATION_APPROVED` | `workflow/verification_service.rs` | `details.incident_id` | `test_slice_g_full_verification` |
| **Task Verified** | `TASK_VERIFIED` | `workflow/verification_service.rs` | `details.incident_id` | `test_slice_g_full_verification` |
| **Incident Resolved** | `INCIDENT_RESOLVED` | `workflow/verification_service.rs` | `resource_type: incident` | `test_slice_g_full_verification` |
| **Verified Outcome Persistence**| `OUTCOME_RECORDED` | `workflow/outcome_service.rs` | `details.incident_id` | `test_invariants_21_to_30` |

---

## Reconciliation Analysis
- **13 Demo Commands**: Map cleanly to 18 fine-grained backend audit events.
- **Replay Accuracy**: The audit replay query (`SELECT * FROM audit_events WHERE resource_id = ? OR details LIKE ?`) reconstructs the exact 18-event chronological sequence without synthetic event generation.
