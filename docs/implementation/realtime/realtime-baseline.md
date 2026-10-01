# OpsPilot Phase 5 Realtime Baseline

## 1. Executive Summary

Phase 5 establishes **reliable backend propagation and live operational awareness** across OpsPilot.

While Phase 4 introduced the `domain_events` transactional outbox table, client interfaces (PWA) previously relied on manual user refreshes to observe operational state changes. Phase 5 connects backend outbox events to a Server-Sent Events (SSE) realtime transport (`/api/v1/stream`), providing instant live updates without compromising backend data authority.

---

## 2. Core Operational Flow Baseline

```text
Technician Action (e.g. `complete_task`)
         │
         ▼
Axum Rust Backend Transaction
  ├── 1. Update Domain Table (`tasks`)
  ├── 2. Persist Outbox Event (`domain_events`, `event_type = 'TASK_COMPLETED'`)
  └── 3. Persist Audit Record (`audit_events`)
         │
         ▼
Transactional Outbox Dispatcher
         │
         ▼
SSE Realtime Transport (`/api/v1/stream`)
         │
         ▼
PWA Client Event Notification ──► Authoritative Refetch (`GET /api/v1/tasks/:id`)
```

---

## 3. Key Baseline Principles

1. **Relational Source of Truth**: The database remains authoritative; realtime messages are lightweight notifications.
2. **Refetch Strategy**: Realtime events inform the client *that* something changed. The client refetches authoritative state from Rust REST endpoints.
3. **No External Brokers**: Built entirely using Tokio broadcast channels and SQL outbox persistence; zero Kafka/Redis dependencies.
