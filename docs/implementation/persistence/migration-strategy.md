# OpsPilot Database Migration Strategy

## 1. Migration Philosophy

1. **Versioned Declarative SQL**: All schema changes are stored in versioned `.sql` migration files located in `services/api/migrations/`.
2. **Deterministic Execution**: Migrations are applied in strict numerical sequence at database startup.
3. **Decoupled Demo Seeding**: Schema creation is strictly independent from demo data seeding.
4. **Idempotency**: All `CREATE TABLE` and `CREATE INDEX` statements include `IF NOT EXISTS` guards.

---

## 2. Migration Directory Structure

```text
services/api/migrations/
├── 0001_initial_schema.sql         <-- Initial 14-table schema & indexes
```

---

## 3. Deployment Flow

```text
Database Startup
       │
       ▼
Execute Migrations (`0001_initial_schema.sql`)
       │
       ▼
Check Incident Count (`SELECT COUNT(*) FROM incidents`)
       │
       ├──── Count == 0 AND DEMO_MODE != "production" ──► Trigger Seed (`seed_canonical_data`)
       │
       └──── Count > 0 OR DEMO_MODE == "production" ───► Proceed cleanly without seeding
```
