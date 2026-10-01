# Data Lifecycle & Archival Policies — OpsPilot Phase 10

## Retention Lifecycle

| Domain | Active Tier | Retention Policy | Archival Target |
|---|---|---|---|
| **Incidents & Tasks** | PostgreSQL Hot Tier | 2 Years Active | S3 Parquet Cold Storage |
| **Evidence Blobs** | Object Storage Hot Tier | 7 Years | Glacier Immutable Vault |
| **Audit Events** | Relational Audit Table | 7 Years (Compliance) | Immutable WORM Storage |
| **Domain Events** | Outbox Table | 30 Days | Archived Event Log |
