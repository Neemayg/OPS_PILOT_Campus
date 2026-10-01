# OpsPilot Transactional Outbox Strategy

## 1. Outbox Pattern Implementation

OpsPilot implements the **Transactional Outbox Pattern** directly inside the relational database (`domain_events` table):

```text
Domain Operation (e.g. `complete_task`)
         │
         ▼
Open Transaction (`let mut tx = pool.begin().await?`)
  ├── Update `tasks` table (`status = 'COMPLETED'`)
  ├── Insert `domain_events` record (`event_type = 'TASK_COMPLETED'`, `processed = 0`)
  └── Insert `audit_events` record
         │
         ▼
Commit Transaction (`tx.commit().await?`)
```

---

## 2. Advantages over External Brokers

1. **Zero Dual-Write Race Conditions**: State changes and event emissions cannot diverge because they execute inside the same database transaction.
2. **Zero Infrastructure Complexity**: No need for external Kafka, RabbitMQ, or NATS setup during development or single-node deployments.
3. **Engine Portability**: Works identically across both SQLite and PostgreSQL.
