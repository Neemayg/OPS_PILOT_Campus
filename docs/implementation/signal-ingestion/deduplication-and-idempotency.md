# OpsPilot Deduplication & Idempotency Architecture

## 1. Source-Level Idempotency Guarantees

External systems frequently retry webhook deliveries due to network retries. OpsPilot guarantees idempotency:

```text
Incoming Signal Payload (`source` + `source_event_id`)
                       │
                       ▼
Query `incoming_signals` Table (`WHERE source = ? AND source_event_id = ?`)
                       │
        ┌──────────────┴──────────────┐
        ▼                             ▼
Record Found                   Record Not Found
Return Existing Response       Insert `sig-xxx` Signal
(`deduplicated: true`)         Create `OP-xxxxx` Incident
```

---

## 2. Advantages

- Prevents duplicate incident creation on webhook retries.
- Preserves the original `signal_id`, `incident_id`, and `received_at` timestamps.
