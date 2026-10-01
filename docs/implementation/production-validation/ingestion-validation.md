# Signal Ingestion & Source Adapter Validation — OpsPilot Phase 11

## Architecture (`services/api/src/http/handlers/ingest.rs` & `domain/signal.rs`)
Handles external signal ingestion via webhooks, source normalization, and deduplication.

## Validation Scenarios

1. **Webhook Processing (`/api/v1/ingest/webhook`)**:
   - `VERIFIED`: Converts external JSON payloads into canonical `ExtractedSignal` structures.

2. **Deduplication (`source` + `source_event_id`)**:
   - `VERIFIED`: Re-submitting identical `source_event_id` returns cached signal status without creating duplicate incidents.

3. **Malformed Payload Handling**:
   - `VERIFIED`: Empty or invalid payload returns HTTP 400 Bad Request without breaking backend handlers.
