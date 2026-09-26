# OpsPilot — Domain Model & State Machine Freeze

## Status: FROZEN

This document locks the canonical domain models, state transition machines, and entity boundaries across the OpsPilot backend.

---

## 1. Domain Entities & Schemas

### Incident (`OP-XXXXXX`)
- **Fields**: `id`, `raw_signal`, `reporter_id`, `location_id`, `asset_id`, `status`, `created_at`, `updated_at`.
- **States**: `reported` → `resolved`.
- **Rule**: An incident moves to `resolved` ONLY upon supervisor verification approval (`POST /api/v1/tasks/{id}/verify`). Technician completion or AI analysis alone NEVER resolves an incident.

### Task (`TSK-XXXXXX`)
- **Fields**: `id`, `incident_id`, `policy_evaluation_id`, `decision_id`, `context_id`, `title`, `description`, `assigned_to`, `assigned_by`, `required_role`, `status`, `created_at`, `updated_at`, `started_at`, `completed_at`.
- **States**:
  - `pending_approval` (Requires supervisor approval if policy demands)
  - `open` (Approved / executable task ready for assignment)
  - `assigned` (Assigned to eligible technician)
  - `in_progress` (Technician work started)
  - `awaiting_verification` (Technician work completed, pending verification signoff)
  - `verified` (Supervisor verification signoff complete)
- **Rule**: Lifecycle skipping is strictly prohibited (`INVALID_TASK_STATE`, `HTTP 409`).

### Evidence (`EVI-XXXXXX`)
- **Fields**: `id`, `task_id`, `incident_id`, `submitted_by`, `evidence_type`, `storage_reference`, `mime_type`, `file_size`, `checksum`, `submitted_at`, `metadata`, `status`.
- **Types**: `PHOTO`, `NOTE`, `SENSOR`, `CHECKLIST`.

### Verification (`VRF-XXXXXX`)
- **Fields**: `id`, `task_id`, `incident_id`, `verifier_id`, `verifier_role`, `result`, `verification_rule_version`, `rule_trace`, `evidence_ids`, `checklist_status`, `comments`, `created_at`.
- **Results**: `VERIFIED`, `EVIDENCE_INCOMPLETE`, `REWORK_REQUIRED`, `REJECTED`.

### Outcome (`OUT-XXXXXX`)
- **Fields**: `id`, `incident_id`, `task_id`, `verification_id`, `result`, `resolution_type`, `resolved_at`, `resolution_duration_seconds`, `rework_count`, `verification_status`, `actor_id`, `actor_role`, `asset_id`, `location_id`, `notes`, `created_at`.
- **Rule**: Durable, immutable verified outcome created strictly inside database transaction during verification signoff.

---

## 2. State Machine Rules
1. **Technician Completion ≠ Verification**: Task status moves to `awaiting_verification`. Incident remains unresolved.
2. **Verification → Outcome**: Supervisor signoff creates `Outcome` record and transitions Incident to `resolved`.
3. **Outcome → Historical Memory**: Outcomes update asset/location history and operational metrics without mutating operational state.
