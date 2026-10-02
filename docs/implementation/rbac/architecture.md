# RBAC Architecture & Session Security

## 1. Executive Overview
Phase 27 establishes real-world Role-Based Access Control (RBAC) and authenticated session persistence for OpsPilot. Role definitions and data access boundaries are strictly calculated and enforced in the Rust control plane (`services/api/src/domain/rbac.rs` and `services/api/src/workflow/rbac_service.rs`), preventing frontend state bypass.

## 2. Canonical User Roles

| Role | Target Persona | Primary Responsibilities | Data Scope Boundary |
|---|---|---|---|
| **REPORTER** | Teacher, Student, Department Staff | Submit issue reports, track public status timeline, confirm resolution | Own submitted incidents only |
| **TRIAGE_MANAGER** | Facility Manager, Helpdesk Operator | Review incoming queue, confirm priority, assign teams/technicians | Organization / Department scope |
| **TECHNICIAN** | Field Maintenance Engineer | View assigned tasks, follow SOP, record physical actions, upload evidence | Assigned / Authorized tasks only |
| **SUPERVISOR** | Quality Inspector, Verifier | Review evidence dossier, verify criteria, approve closure or rework | Authorized verification scope |
| **ADMIN** | System Administrator | Manage users, roles, hierarchy, integrations, and policy rules | System-wide tenant scope |

## 3. Auth Endpoints & Session Management
- `GET /api/v1/auth/me`: Resolves active session token against SQLite `user_sessions` table and returns authenticated `AuthUser` profile.
- `POST /api/v1/auth/login`: Authenticates user or provisions role-specific identity, persisting session token.
- `POST /api/v1/auth/logout`: Invalidates session token.
