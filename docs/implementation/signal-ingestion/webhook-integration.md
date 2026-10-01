# OpsPilot Webhook Integration Architecture

## 1. Webhook Ingestion Endpoint

OpsPilot exposes `/api/v1/ingest/webhook` for external webhook ingestion:

```text
HTTP POST /api/v1/ingest/webhook
Headers:
  x-source-secret: <secret>
Body:
  {
    "source": "WEBHOOK",
    "source_event_id": "evt-ext-10029",
    "raw_content": "HVAC Water Leak detected in Room 204",
    "location_id": "loc-room-204",
    "asset_id": "ast-ac-204"
  }
```

---

## 2. Ingestion Response Format

```json
{
  "signal_id": "sig-8f2a1b9c",
  "source": "WEBHOOK",
  "source_event_id": "evt-ext-10029",
  "status": "ACCEPTED",
  "incident_id": "OP-849201",
  "deduplicated": false,
  "received_at": "2026-10-01T19:20:00Z"
}
```
