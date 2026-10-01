# OpsPilot Backend Authorization Model

## 1. Architecture Overview

OpsPilot Phase 2 implements a backend-enforced, database-backed operational authorization model:

```text
HTTP / CLI Request (x-actor-id)
         │
         ▼
Axum Handler Layer
         │
         ▼
UserService::resolve_actor(&pool, actor_id)
         │
         ▼
SQLite DB `users` Table Lookup
 ├── Is Active? (is_active == 1)
 ├── Role & Permissions (REPORTER, TECHNICIAN, SUPERVISOR, FACILITIES_MANAGER)
 ├── Team Membership (HVAC, Electrical, Plumbing, Facilities Operations)
 └── Scope Boundary (Science Complex, Main Campus)
         │
         ▼
Backend Action & Policy Enforcement
 ├── Task Assignment & Eligibility Check
 ├── Verification Supervisor Authorization Check
 └── Audit Event Identity Attestation
```

---

## 2. Key Authorization Principles

1. **Backend Authority**: Authorization rules are strictly evaluated inside Rust services (`services/api/src/workflow/`).
2. **Header Neutralization**: Headers like `x-actor-authority` passed by clients are ignored; authority is derived exclusively from `UserRow` database records.
3. **Policy Engine Integration**: Deterministic policy evaluation combines incident risk context with backend-resolved actor roles.
4. **State Machine Guards**: Task state transitions (`Pending` -> `Assigned` -> `In Progress` -> `Completed` -> `Verified`) enforce actor role eligibility.
