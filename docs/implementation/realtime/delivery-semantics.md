# OpsPilot Realtime Delivery Semantics

## 1. Delivery Guarantees

OpsPilot establishes **at-least-once delivery semantics** with **authoritative client refetching**:

```text
Backend Event Emitted
         │
         ▼
Persisted in Outbox (`domain_events`, `processed = 0`)
         │
         ▼
Broadcast via SSE Stream (`/api/v1/stream`)
         │
         ▼
PWA Client Receives Event Signal
         │
         ▼
Refetch Authoritative Resource (`GET /api/v1/tasks/:id`)
```

---

## 2. Refetch Architecture vs. Event State Trust

- **No Event State Reliance**: The PWA client treats the SSE message solely as a change notification ("Task X updated").
- **Authoritative REST Fetch**: The client issues standard REST queries to fetch confirmed backend state.
- **Idempotent UI Rendering**: Prevents race conditions or client UI drift if events arrive out of order or multiple times.
