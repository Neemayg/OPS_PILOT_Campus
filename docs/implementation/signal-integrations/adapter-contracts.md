# Signal Adapter Contracts — OpsPilot Phase 13

## Canonical Ingestion Request Contract (`WebhookIngestRequest`)

```json
{
  "source": "Webhook | Email | Voice | IoT | PWA | CLI",
  "source_event_id": "evt-unique-source-id-12345",
  "raw_content": "Block B ke 204 mein AC-204 se paani leak ho raha hai",
  "location_id": "LOC-ROOM-204",
  "asset_id": "AST-HVAC-204",
  "reporter_id": "REP-1",
  "metadata": {
    "channel_type": "webhook_json",
    "language_hint": "Hinglish",
    "client_ip": "192.168.1.50"
  }
}
```

## Canonical Ingestion Response Contract (`CanonicalSignalResponse`)

```json
{
  "signal_id": "sig-8f92a1b0",
  "source": "Webhook",
  "source_event_id": "evt-unique-source-id-12345",
  "status": "ACCEPTED",
  "incident_id": "OP-204819",
  "deduplicated": false,
  "received_at": "2026-10-01T20:30:00Z"
}
```
