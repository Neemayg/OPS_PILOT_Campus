# OpsPilot Phase 3 Persistence Baseline

## 1. Executive Summary

Phase 3 transitions OpsPilot from a local SQLite-only model to a **production-ready, durable multi-database architecture** supporting both SQLite (for local development and isolated testing) and **PostgreSQL** (for production deployments), alongside structured object storage abstraction for binary evidence.

---

## 2. Current Persistence Architecture Audit

### SQL Engine & Driver
- **Current Driver**: SQLx with `Sqlite` driver (`sqlx::SqlitePoolOptions`).
- **Connection Type**: `pub type DbPool = Pool<Sqlite>`.
- **Database URL Formats**: Defaults to `sqlite:opspilot.db` or `sqlite::memory:`.

### Schema Management
- **Schema Creation**: Hardcoded raw SQL string inside `run_migrations()` in `db/mod.rs` executed on app startup via `sqlx::query(...).execute(pool)`.
- **Migration History**: Lack of versioned migration files or migration status tracking table.

### Seed & Demo Boundary
- **Auto-Seeding**: When `SELECT COUNT(*) FROM incidents` returns 0 and `DEMO_MODE` is not `false`/`production`, `seed_canonical_data` populates incidents, context, decisions, policies, tasks, evidence, verifications, outcomes, and seed users.
- **Production Guard**: Auto-seeding is gated by `DEMO_MODE != "production"`.

### Relational Schema (14 Tables)
1. `users` — Actor profiles (id, name, role, team, scope, is_active).
2. `incidents` — Operational incident signals.
3. `audit_events` — Immutable audit trail.
4. `incident_understandings` — Gemini AI perception logs.
5. `incident_contexts` — Operational Knowledge Framework context graphs.
6. `incident_decisions` — Laya typed decision outputs.
7. `incident_policy_evaluations` — Deterministic policy engine evaluations.
8. `tasks` — Execution units with status lifecycle.
9. `task_approvals` — Protected action approval sign-offs.
10. `task_notifications` — Dispatch logs.
11. `evidence` — Structured evidence metadata & binary pointers.
12. `evidence_analyses` — AI evidence completion/risk assessments.
13. `verifications` — Supervisor deterministic verification records.
14. `outcomes` — Verified operational outcomes.

### Evidence Storage Baseline
- Binary payloads (images, documents, notes) stored on local filesystem (`./storage` directory).
- Metadata stored in `evidence` table (`storage_reference`, `checksum`, `mime_type`, `file_size`, `metadata`).

---

## 3. Key Gaps to Target Architecture

1. **PostgreSQL Compatibility**: SQL types (`TEXT`, `INTEGER`, `REAL`) map cleanly, but PostgreSQL uses `sqlx::Any` or explicit driver support (`postgres` feature in SQLx).
2. **Deterministic Migration Strategy**: Versioned migration files (`migrations/`) separating schema creation from seed data.
3. **Object Storage Abstraction**: Clean separation between structured metadata in PostgreSQL and binary content in Object Storage (S3 / local filesystem fallback).
