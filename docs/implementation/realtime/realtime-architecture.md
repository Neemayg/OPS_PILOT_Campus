# OpsPilot Realtime Propagation Architecture

## 1. Realtime Pipeline Overview

```text
Domain Event Emission (Phase 4 Outbox)
                 │
                 ▼
     Tokio Broadcast Dispatcher
                 │
                 ▼
  Axum Server-Sent Events (SSE) Handler (`/api/v1/stream`)
                 │
                 ├── 1. Authenticate Actor & Role via `x-actor-id`
                 ├── 2. Apply Event Scoping / Role Filtering
                 └── 3. Stream SSE Data Frames to Connected PWA Clients
                                 │
                                 ▼
                     Next.js PWA Client Listener
                                 │
                                 ▼
                   Trigger Refetch of Updated State
```

---

## 2. Server-Sent Events (SSE) Rationale

- **Unidirectional Efficiency**: Operational coordination primarily requires server -> client updates (state changes, task assignments, verification readiness).
- **HTTP Standard Compatibility**: Native browser `EventSource` API handles automatic reconnection, stream heartbeats, and correlation headers seamlessly over standard HTTP/1.1 and HTTP/2 connections.
- **Zero WebSocket Overhead**: Avoids complex bidirectional protocol state machines while remaining fully compatible with RESTful Axum middleware.
