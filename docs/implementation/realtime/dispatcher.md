# OpsPilot Outbox Event Dispatcher

## 1. Outbox Claim & Broadcast Strategy

The Outbox Dispatcher operates as an in-process Tokio worker inside the Axum application:

1. **Polling / Claim Loop**: Queries `domain_events` where `processed == 0` ordered by `created_at ASC`.
2. **Broadcaster**: Transmits event records to the shared `tokio::sync::broadcast::Sender<DomainEventRecord>` channel.
3. **Outbox Status Mark**: Marks events as `processed = 1` in the database upon successful broadcast.
4. **Resilience**: If an app restart occurs, unprocessed events are read on startup and safely broadcast.

---

## 2. In-Process Dispatcher Engine

- **Capacity**: Tokio broadcast channel with buffer capacity of 1,024 events.
- **Backpressure Handling**: If a slow web client lags behind the broadcast channel, `EventSource` auto-reconnects and refetches active resources cleanly.
