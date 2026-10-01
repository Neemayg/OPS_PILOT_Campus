# OpsPilot Backup & Disaster Recovery Strategy

## 1. Data Categorization & Criticality

| Data Category | Target Store | Recovery Point Objective (RPO) | Recovery Time Objective (RTO) |
| :--- | :--- | :--- | :--- |
| **Operational Incidents & Tasks** | PostgreSQL | < 5 minutes (WAL archiving) | < 1 hour |
| **Verification & Audit Events** | PostgreSQL | 0 (Synchronous WAL commit) | < 1 hour |
| **Binary Evidence Media** | S3 / Object Storage | < 15 minutes (Bucket replication) | < 2 hours |
| **Demo Datasets** | SQLite / Seed Script | N/A (Deterministic re-seed) | Instant |

---

## 2. PostgreSQL Backup Procedures

1. **Automated Daily Snapshots**: Full database dump using `pg_dump` or managed cloud snapshots (e.g. Render PostgreSQL managed backups).
2. **Continuous WAL Archiving**: Point-in-time recovery (PITR) enabled via Write-Ahead Logging.
3. **Restoration Protocol**:
   - Provision target PostgreSQL instance.
   - Restore target snapshot.
   - Apply continuous WAL logs up to target restore timestamp.
   - Run `cargo check` / backend initialization to confirm schema version compatibility.
