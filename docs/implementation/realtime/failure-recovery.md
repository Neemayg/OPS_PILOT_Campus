# OpsPilot Realtime Failure Recovery & Resilience

## 1. Disconnect & Reconnect Strategy

```text
SSE Disconnection (Network Flake / Server Restart)
         │
         ▼
Browser `EventSource` Auto-Retry
         │
         ▼
Re-establish Connection to `/api/v1/stream`
         │
         ▼
Send System Handshake (`event: system`)
         │
         ▼
PWA Executes Initial Active State Synchronization (`list_incidents`, `list_tasks`)
```

---

## 2. Failure Isolation

1. **Unblocked Domain Operations**: If SSE client streaming experiences network delays or drops, backend domain database mutations (`tx.commit()`) complete cleanly without waiting.
2. **Outbox Durability**: Unprocessed outbox records remain safely stored in `domain_events` for polling catch-up upon client reconnection.
