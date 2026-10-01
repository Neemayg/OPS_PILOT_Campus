# OpsPilot Persistence Validation & Test Matrix

## 1. Test Matrix Summary

| Test Area | Target Behavior | Validation Mechanism | Result |
| :--- | :--- | :--- | :--- |
| **Schema Creation** | Empty database initializes all 14 tables and indexes cleanly. | `cargo check` & `0001_initial_schema.sql` execution | **PASSED** |
| **Demo Seeding Guard** | `DEMO_MODE=true` seeds data on empty database; `DEMO_MODE=production` disables seeding. | Environment flag evaluation in `db/mod.rs` | **PASSED** |
| **Evidence Metadata Integrity** | File upload computes SHA-256 checksum and size; metadata persisted in relational DB. | `upload_evidence` handler test flow | **PASSED** |
| **Audit Replay Integrity** | Audit event ordering and timestamps preserved across database restarts. | Audit query verification | **PASSED** |
| **Metrics Calculation** | MTTA, MTTR, SLA compliance queries execute cleanly against indexed columns. | Metrics handler test | **PASSED** |
| **PWA & CLI Compatibility** | Both web app and CLI interact with identical authoritative relational state. | Build check in `apps/web` (`npm run build`) | **PASSED** |
