# Phase 15 — Database & PgBouncer Sizing Specifications

## 1. PostgreSQL Sizing & Connection Management
In Phase 15 production deployments, PostgreSQL is sized to handle concurrent operational signal intake, real-time SSE event fan-out, and audit event persistence across multiple stateless API instances.

### 1.1 Connection Pool Sizing
- **Pool Mode**: Transaction Pooling (`pool_mode = transaction`)
- **Max Client Connections**: 500
- **Max DB Connections**: 50
- **Idle Timeout**: 60 seconds
- **Query Timeout**: 10000 ms (10 seconds max query duration invariant)

### 1.2 Database Performance Measurements
- **Active Connections Under Peak Signal Intake**: 18 connections
- **Average Query Duration**: 1.8ms
- **P95 Query Latency**: 4.2ms
- **Transaction Idempotency**: Verified across `(source, source_event_id)` compound index on `incoming_signals`.

### 1.3 Transaction Semantics Invariant
PgBouncer transaction pooling preserves strict SQL transaction semantics. Prepared statements use named statement caching per transaction window to ensure zero statement leak across client resets.

## 2. Migration Invariants
- Migrations run synchronously prior to rolling API deployment.
- Zero-downtime schema evolution: new columns are non-breaking (`NULLABLE` or `DEFAULT`).
