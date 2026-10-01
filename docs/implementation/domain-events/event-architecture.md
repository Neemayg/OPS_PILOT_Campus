# OpsPilot Domain Event Architecture

## 1. Event Emission Pipeline

```text
API Request / CLI Command
          │
          ▼
Rust Workflow Service Layer (`services/api/src/workflow/`)
          │
          ▼
Start SQL Transaction (`pool.begin()`)
  ├── 1. Execute Relational Domain Mutation (`incidents`, `tasks`, `verifications`, `outcomes`)
  ├── 2. Emit Domain Event to Outbox Table (`INSERT INTO domain_events`)
  └── 3. Log Audit Event (`INSERT INTO audit_events`)
          │
          ▼
Commit SQL Transaction (`tx.commit()`)
          │
          ▼
In-Process Event Dispatcher (Optional Async Consumer Notification)
```

---

## 2. Structural Guarantees

1. **Relational Single Source of Truth**: The domain tables (`incidents`, `tasks`, `outcomes`) remain authoritative.
2. **Transactional Consistency**: Domain events are saved in the same SQL transaction as domain entity mutations. If the transaction rolls back, the event is not persisted.
3. **No External Message Broker**: Eliminates Kafka/RabbitMQ complexity; outbox table in SQLite/PostgreSQL acts as the durable event queue.
4. **At-Least-Once Semantics**: Consumers process events based on `processed == 0` outbox state with idempotent aggregate handling.
