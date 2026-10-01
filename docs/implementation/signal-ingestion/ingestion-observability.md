# OpsPilot Ingestion Observability & Diagnostics

## 1. Structured Logging & Auditing

Every ingested signal generates structured tracing logs and audit records:

```json
{
  "timestamp": "2026-10-01T19:20:00Z",
  "event": "SIGNAL_INGESTED",
  "signal_id": "sig-8f2a1b9c",
  "source": "WEBHOOK",
  "source_event_id": "evt-ext-10029",
  "incident_id": "OP-849201",
  "status": "ACCEPTED"
}
```

---

## 2. Ingestion Status Tracking

Operators can query signal status:
- `RECEIVED`: Signal delivered to endpoint.
- `ACCEPTED`: Signal validated, normalized, and incident instantiated.
- `DEDUPLICATED`: Duplicate delivery detected; existing signal returned.
- `REJECTED`: Signal validation failed.
