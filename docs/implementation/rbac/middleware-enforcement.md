# Server-Side RBAC & Middleware Enforcement

## Overview

OpsPilot enforces Role-Based Access Control (RBAC) at the server boundary in Axum. Authorization logic is not deferred to the frontend.

## Authentication Mechanism

1. **Session Tokens**: Clients submit a `Bearer sess-xxx` header with HTTP requests.
2. **Extractor Logic**: The `FromRequestParts` implementation for `AuthenticatedActor` extracts the token, queries the `user_sessions` SQLite table, validates expiration (`expires_at`), and hydrates user details (including `role` and `tenant_id`).
3. **Active Status Check**: Suspended or inactive users (`is_active = 0`) are immediately rejected with HTTP 401 Unauthorized.

```rust
// Axum Extractor Implementation
impl<S> FromRequestParts<S> for AuthenticatedActor
where
    S: Send + Sync,
{
    type Rejection = StatusCode;
    // Validates bearer session token against SQLite user_sessions table
}
```

## Role Hierarchy & Permissions

| Role | Permitted Actions |
|---|---|
| `REPORTER` | Submit incidents, view own incidents, respond to info requests |
| `TRIAGE_MANAGER` / `MANAGER` | View triage queue, confirm priority, assign tasks, dispatch technicians |
| `TECHNICIAN` | View assigned tasks, start work, record SOP steps, upload evidence, submit for verification |
| `SUPERVISOR` | Inspect completed evidence, evaluate verification criteria, approve closure, request rework |
| `ADMIN` | System configuration, user role management, policy adjustments, full audit inspection |

## Separation of Duties Enforcement

OpsPilot prevents self-verification:
- **Technician Restriction**: A Technician cannot call `/api/v1/outcome-verification/verify` to self-close an incident.
- **Supervisor Conflict Check**: If the Supervisor attempting verification was assigned as the primary technician for the work package, the API returns `403 Forbidden` (`SUPERVISOR_CANNOT_VERIFY_OWN_WORK`).
