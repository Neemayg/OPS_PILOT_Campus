# Signal Intake Testing Matrix — OpsPilot Phase 13

## Automated Test Matrix

| Test Suite | Scenario | Expected Behavior | Category / Result |
|---|---|---|---|
| **Webhook Integration** | Valid `POST /api/v1/ingest/webhook` | Returns HTTP 200, creates signal & incident | `VERIFIED` (Passed) |
| **Deduplication Check** | Re-sent identical `(source, source_event_id)` | Returns HTTP 200, `deduplicated: true` | `VERIFIED` (Passed) |
| **Malformed Payload** | Empty `raw_content` or `source_event_id` | Returns HTTP 400 Bad Request | `VERIFIED` (Passed) |
| **Secret Signature Validation** | Header `x-source-secret` provided | Validates signature before accepting signal | `VERIFIED` (Passed) |
| **Signal Listing** | `GET /api/v1/ingest/signals` | Returns latest normalized signal details | `VERIFIED` (Passed) |
| **Full Closed Loop** | Signal $\rightarrow$ Verify $\rightarrow$ Memory | 26 integration tests pass in `cargo test` | `VERIFIED` (Passed) |
