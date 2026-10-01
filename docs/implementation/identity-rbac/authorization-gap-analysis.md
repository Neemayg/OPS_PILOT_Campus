# OpsPilot Authorization Gap Analysis & Fixes

## 1. Identified Authorization Gaps

### Gap 1: Client-Supplied Authority Header Trust
- **Problem**: Handlers previously read `x-actor-authority` directly from incoming HTTP request headers. A malicious HTTP client could pass `x-actor-authority: SUPERVISOR` to escalate privileges.
- **Resolution**: Updated `get_actor_info` across Rust handlers to query `users` database table by `x-actor-id`, deriving `role`, `team`, and `scope` from authoritative SQLite backend records.

### Gap 2: Inactive / Out-of-Scope Technician Assignment
- **Problem**: Task assignment previously allowed assigning tasks to inactive technicians or arbitrary string IDs.
- **Resolution**: Updated `assign_task` in `TaskWorkflowService` to validate user existence, active status (`is_active == 1`), technician role, and team matching in database.

### Gap 3: Verification Impersonation Protection
- **Problem**: Verification approval endpoints needed server-enforced authority checks verifying the actor's role in the database is `SUPERVISOR` or `FACILITIES_MANAGER`.
- **Resolution**: Updated `VerificationWorkflowService::verify_task` to query the actor's user record in SQLite and verify supervisor authority.

---

## 2. Shared PWA & CLI Identity Contract

- Both Next.js PWA and Rust CLI supply `x-actor-id: <user_id>` header.
- The Rust backend resolves `user_id` to its `UserRow` in SQLite to enforce RBAC rules.
