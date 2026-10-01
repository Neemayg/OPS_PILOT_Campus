# OpsPilot Phase 1 Backend Baseline Audit

## 1. System Architecture & Boundaries

OpsPilot uses a single authoritative Rust backend (`services/api` built with Axum, Tokio, SQLx SQLite):

```text
[ Next.js PWA ]  ──┐
                   ├──> [ Axum HTTP REST Router ] ──> [ Domain Workflow Services ] ──> [ SQLite DB ]
[ Rust CLI ]     ──┘
```

- **Single Authority**: Rust Axum Core owns all domain workflow state machine transitions (`incidents`, `tasks`, `policy_evaluations`, `verifications`, `outcomes`).
- **Clients**: Next.js PWA (`apps/web`) and Rust CLI interact with identical REST API endpoints.

---

## 2. Hardening Audit Findings

1. **State Machine Integrity**:
   - `TaskWorkflowService` enforces strict state transitions (`assigned` -> `in_progress` -> `completed` -> `verified`).
   - Terminal states prevent unauthorized re-assignment or invalid state jumps.
2. **Transactional Safety**:
   - Critical multi-table operations (e.g. `start_task`, `complete_task`, `verify_task`, `upload_evidence`) execute within explicit `sqlx::Transaction` blocks (`let mut tx = pool.begin().await?`), ensuring state updates and corresponding `audit_events` rows succeed atomically or roll back completely.
3. **Idempotency & Duplicate Protection**:
   - State transition methods (`start_task`, `complete_task`) feature idempotent guards returning the current state if called repeatedly with identical state parameters.
4. **Input Safety & Query Boundaries**:
   - Enforced `LIMIT 100` bounds on `list_incidents` and `list_tasks` queries to prevent unbounded memory allocation under heavy load.
   - Enforced 10MB file size limit on evidence file uploads.
5. **Environment Boundary**:
   - `DEMO_MODE` environment variable explicitly controls auto-seeding of empty databases, preventing accidental data insertion in true production deployments.
