# OpsPilot Reliability & Input Hardening Specifications

## 1. Request Input & Query Boundaries

1. **Unbounded Query Bounds**:
   - `list_incidents` (`services/api/src/http/handlers/incidents.rs`): Appended `ORDER BY created_at DESC LIMIT 100` to guarantee bounded query memory.
   - `list_tasks` (`services/api/src/workflow/task_service.rs`): Appended `ORDER BY created_at DESC LIMIT 100` to limit result set allocations.
2. **Evidence Upload Limits**:
   - `upload_evidence` (`services/api/src/workflow/verification_service.rs`): Enforced 10MB (`10 * 1024 * 1024` bytes) hard ceiling on file payload sizes.
   - Enforced MIME type validation (`image/*`, `application/json`, `text/plain`).

---

## 2. Transactional & Idempotency Rules

1. **Atomic Audit Logging**:
   - State transition methods execute `log_audit_event_tx` within the active `sqlx::Transaction`. If a transaction fails, audit events are rolled back cleanly, avoiding false positive audit records.
2. **Idempotent Task Actions**:
   - Calling `start_task` on an already `in_progress` task returns the current task object without throwing an exception or re-triggering duplicate notifications.
   - Calling `complete_task` on an already `awaiting_verification` task returns the task without duplicate status updates.
