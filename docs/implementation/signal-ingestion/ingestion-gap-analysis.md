# OpsPilot Ingestion Gap Analysis

## 1. Ingestion Capabilities Gap Analysis

| Ingestion Capability | Baseline State (Pre-Phase 8) | Target Phase 8 State | Resolution |
| :--- | :--- | :--- | :--- |
| **Incoming Signal Store** | Implicit in `incidents` table | Dedicated `incoming_signals` table | Add DDL for `incoming_signals` with indexing on `(source, source_event_id)` |
| **Source Idempotency** | None | Source-level deduplication | Check `(source, source_event_id)` before processing; return existing signal on retry |
| **Webhook Endpoint** | Missing | Dedicated `/api/v1/ingest/webhook` endpoint | Implement secured handler in `http/handlers/ingest.rs` |
| **Source Attribution** | `reporter_id` optional string | Explicit `source_type` (`WEBHOOK`, `EMAIL`, `IOT_SENSOR`, `PWA`, `CLI`) | Store source metadata on `incoming_signals` and `audit_events` |
| **Signal Normalization** | Raw string text | Normalized JSON payload structure | Transform vendor payloads into canonical `CanonicalSignalResponse` |

---

## 2. Invariant Architectural Principles

- External adapters absorb source-specific payload complexity.
- External signals do **not** bypass Policy Engine rules, supervisor verification, or actor authorization bounds.
