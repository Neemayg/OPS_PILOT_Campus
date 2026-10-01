# Signal Deduplication Architecture — OpsPilot Phase 13

## Deduplication Logic

1. **Source Event Idempotency Key (`source` + `source_event_id`)**:
   - `SELECT * FROM incoming_signals WHERE source = ? AND source_event_id = ?`
   - If match found, backend logs `Deduplicated incoming operational signal` and returns cached `CanonicalSignalResponse` with `deduplicated: true`.

2. **No Duplicate Incident Creation**:
   - Re-delivered webhooks or duplicate sensor bursts do not trigger duplicate incidents, domain events, or task assignments.

3. **Audit & Traceability**:
   - Deduplicated events record `SIGNAL_DEDUPLICATED` in audit logs.
