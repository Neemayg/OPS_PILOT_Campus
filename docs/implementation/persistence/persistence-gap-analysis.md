# OpsPilot Persistence Gap Analysis

## 1. Relational Database Gaps

| Area | Current SQLite Behavior | Target Production (PostgreSQL) | Gap Resolution |
| :--- | :--- | :--- | :--- |
| **Driver Selection** | `sqlx::SqlitePoolOptions` hardcoded in `db/mod.rs` | Dynamic database pool initialization based on `DATABASE_URL` prefix | Implement `AnyPool` or dual-pool driver wrapper supporting `postgres://` and `sqlite://` |
| **SQL Type System** | `TEXT`, `INTEGER`, `REAL` | `VARCHAR/TEXT`, `BOOLEAN/INT`, `TIMESTAMPTZ`, `JSONB` | Normalize queries to use standard SQL types compatible with both engines |
| **Boolean Handling** | `INTEGER` (`1` / `0`) | `BOOLEAN` / `INTEGER` compatible mapping | Use integer flags (`1` / `0`) in domain models for cross-engine SQL compatibility |
| **Transactions** | SQLite single-writer lock | PostgreSQL MVCC multi-writer transactions | SQLx transactions (`pool.begin()`) work identically for both backends |
| **Migrations** | Startup monolithic raw string | Versioned SQL migration files | Introduce SQLx migrations directory `migrations/0001_initial_schema.sql` |

---

## 2. Evidence Storage Gaps

| Area | Local Mode Baseline | Production Target | Gap Resolution |
| :--- | :--- | :--- | :--- |
| **Binary Storage** | `./storage/` local directory | Object Storage (AWS S3 / S3-compatible cloud bucket) | Abstract `StorageBackend` trait with `LocalStorage` and `S3Storage` implementations |
| **Metadata Integrity** | File written -> DB inserted | DB transaction + Object Storage store | Atomic upload flow with checksum verification and clean rollback |
| **Direct Access** | File paths served directly | Pre-signed URLs or authorized stream handler | All binary retrieval passes through Rust backend authorization checks |

---

## 3. Seed & Demo Separation

- **Schema Initialization**: Strictly handled by SQL migrations.
- **Demo Seeding**: Explicitly triggered only when `DEMO_MODE=true` and `SELECT COUNT(*) FROM incidents` is 0.
- **Production Mode**: `DEMO_MODE=production` or `DEMO_MODE=false` disables auto-seeding completely.
