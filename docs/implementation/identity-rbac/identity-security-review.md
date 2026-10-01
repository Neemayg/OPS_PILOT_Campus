# OpsPilot Identity Security Review

## 1. Security Analysis & Controls

| Vulnerability Vector | Threat Description | Rust Backend Control | Status |
| :--- | :--- | :--- | :--- |
| **Privilege Escalation** | Client sends `x-actor-authority: SUPERVISOR` header while logged in as a technician. | `UserService::resolve_actor` ignores client-provided authority and fetches the user's authoritative role directly from SQLite. | **Mitigated** |
| **Actor Impersonation** | Non-existent user ID passed in `x-actor-id`. | `UserService::resolve_actor` verifies `user_id` exists in database and `is_active == 1`. Returns `UserNotFound` or `InactiveUser` error. | **Mitigated** |
| **Verification Bypass** | Technician attempts to call `/api/v1/tasks/:id/verify`. | Handlers check backend-resolved role. If role is not `SUPERVISOR` or `FACILITIES_MANAGER`, return `Forbidden` error. | **Mitigated** |
| **Invalid Task Assignment** | Task assigned to inactive user or wrong team. | `TaskWorkflowService::assign_task` checks assignee exists in `users` table, is active, and possesses matching team scope. | **Mitigated** |
| **Audit Spoofing** | Attacker tampers with historical actor fields in audit events. | Audit events record database-verified `actor_id` and `actor_role` at time of action execution. Audit logs are append-only. | **Mitigated** |

---

## 2. Security Test Matrix

1. **Test 1**: Reporter attempts to approve task verification -> Rejected with `Forbidden` error.
2. **Test 2**: Technician attempts task assignment -> Rejected with `Forbidden` error.
3. **Test 3**: Invalid user ID passed -> Rejected with `UserNotFound` error.
4. **Test 4**: Inactive user attempts task execution -> Rejected with `UserInactive` error.
5. **Test 5**: Supervisor approves valid task verification -> Allowed, recorded in audit replay with trusted actor identity.
