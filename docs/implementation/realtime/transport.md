# OpsPilot Realtime Transport Architecture

## 1. Server-Sent Events (SSE) Protocol

OpsPilot implements Server-Sent Events (SSE) over standard HTTP via `/api/v1/stream`:

```text
HTTP GET /api/v1/stream (x-actor-id)
          │
          ▼
Axum Stream Handler (`stream_events`)
          │
          ├── Frame 1: `event: system` -> Connection handshake details (`actor_id`, `timestamp`)
          ├── Frame 2: `event: domain_event` -> JSON payload of domain event batch
          └── Frame 3: `event: heartbeat` -> Periodic ping payload every 10s
```

---

## 2. Event Payload Framing

```json
event: domain_event
data: {
  "events": [
    {
      "event_id": "evt-8f2a1b9c",
      "event_type": "TASK_COMPLETED",
      "aggregate_type": "TASK",
      "aggregate_id": "task-hvac-01",
      "actor_id": "tech-hvac-01",
      "created_at": "2026-10-01T18:40:00Z"
    }
  ]
}
```

---

## 3. Keep-Alive & Reconnection

- **Heartbeat**: Sent every 10 seconds to maintain connection through HTTP proxies, load balancers, and browser timeouts.
- **Client Auto-Reconnect**: Browser `EventSource` handles connection drop recovery automatically.
