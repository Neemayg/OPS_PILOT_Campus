# OpsPilot Domain Event Catalog

## 1. Domain Event Types

The following typed domain events correspond directly to OpsPilot operational state transitions:

| Event Type | Aggregate Type | Description | Key Payload Fields |
| :--- | :--- | :--- | :--- |
| `INCIDENT_CREATED` | `INCIDENT` | Incident reported by human operator or signal feed. | `raw_signal`, `reporter_id`, `location_id`, `asset_id` |
| `INCIDENT_UNDERSTOOD` | `INCIDENT` | Gemini completed operational understanding analysis. | `category`, `issue`, `confidence`, `understanding_id` |
| `CONTEXT_ASSEMBLED` | `INCIDENT` | Operational Knowledge Framework (OKF) gathered graph context. | `resolved_entities`, `policies`, `history_count` |
| `DECISION_GENERATED` | `INCIDENT` | Laya generated typed operational decision. | `priority`, `routing`, `requires_approval`, `confidence` |
| `POLICY_EVALUATED` | `INCIDENT` | Deterministic policy engine evaluated action rules. | `result`, `permitted_actions`, `blocked_actions` |
| `TASK_CREATED` | `TASK` | Workflow engine instantiated execution unit. | `task_id`, `required_role`, `title` |
| `TASK_APPROVED` | `TASK` | Protected action approved by authorized supervisor. | `approver_id`, `approver_role`, `comments` |
| `TASK_ASSIGNED` | `TASK` | Task assigned to active technician/team. | `assignee_id`, `assigned_by`, `team` |
| `TASK_STARTED` | `TASK` | Technician initiated task execution. | `task_id`, `actor_id`, `started_at` |
| `TASK_COMPLETED` | `TASK` | Technician submitted completed work. | `task_id`, `actor_id`, `completed_at` |
| `EVIDENCE_SUBMITTED` | `EVIDENCE` | Verification evidence (photo/note) attached. | `evidence_id`, `mime_type`, `checksum`, `file_size` |
| `VERIFICATION_EVALUATED` | `VERIFICATION` | Deterministic verification evaluated evidence rules. | `verification_id`, `result`, `checklist_status` |
| `VERIFICATION_APPROVED` | `VERIFICATION` | Supervisor signed off on task verification. | `verifier_id`, `result`, `comments` |
| `OUTCOME_RECORDED` | `OUTCOME` | Verified operational outcome persisted. | `outcome_id`, `resolution_duration_seconds`, `rework_count` |
