# OpsPilot PostgreSQL Production Persistence Architecture

## 1. Architecture Overview

OpsPilot's production target persistence uses **PostgreSQL** to provide multi-writer concurrency, transactional safety, and persistent durability across deployment restarts:

```text
       Next.js PWA / Field Web Clients                OpsPilot Rust CLI
                      │                                      │
                      └───────────────────┬──────────────────┘
                                          │ HTTP / REST API
                                          ▼
                               OpsPilot Axum Backend
                                          │
                  ┌───────────────────────┴───────────────────────┐
                  │                                               │
                  ▼                                               ▼
         SQLx Relational Driver                        Evidence Storage Manager
                  │                                               │
                  ▼                                               ▼
    PostgreSQL Production Instance                  Object Storage (S3 / Blob)
   ├── 14 Relational Tables                        ├── Binary Images / Media
   ├── Transactional Operations                     ├── Immutable Evidence Blobs
   └── Index-Accelerated Metrics                    └── Cryptographic Hash Validation
```

---

## 2. Configuration & Engine Detection

The backend inspects `DATABASE_URL`:
- `sqlite://...` or `sqlite:opspilot.db` -> Local / Development / Testing mode with SQLite engine.
- `postgres://...` or `postgresql://...` -> Production mode with PostgreSQL engine.

---

## 3. Data Type & Schema Mapping

| SQL Entity | SQLite Storage Type | PostgreSQL Target Type |
| :--- | :--- | :--- |
| Primary / Foreign Keys | `TEXT` (UUID string) | `VARCHAR(64)` / `UUID` |
| JSON Payloads | `TEXT` | `JSONB` / `TEXT` |
| Boolean Flags | `INTEGER` (`0` or `1`) | `BOOLEAN` / `INTEGER` |
| Timestamps | `TEXT` (ISO 8601 UTC) | `TIMESTAMPTZ` / `VARCHAR` |
| Confidence Scores | `REAL` | `DOUBLE PRECISION` |
