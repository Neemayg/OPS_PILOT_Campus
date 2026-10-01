# OpsPilot Phase 8 Signal Ingestion Baseline

## 1. Executive Summary

Phase 8 evolves OpsPilot from a platform where incidents are manually reported into a **universal operational intelligence layer** capable of ingesting, normalizing, deduplicating, and correlating operational signals from multiple external sources (PWA, CLI, Webhooks, Email, IoT Sensors, Building Management Systems).

All external signals converge on the same canonical domain pipeline.

---

## 2. Universal Signal Processing Loop

```text
External Source (Webhook / Sensor / Email / PWA / CLI)
                        │
                        ▼
         Source Adapter & Validation Layer
                        │
                        ▼
    Deduplication Check (`source` + `source_event_id`)
                        │
                        ▼
   Canonical Ingestion Record (`incoming_signals` Table)
                        │
                        ▼
         OpsPilot Operational Incident (`OP-xxxxx`)
                        │
                        ▼
     Understand ➔ Context ➔ Decide ➔ Govern ➔ Execute ➔ Verify ➔ Outcome
```

---

## 3. Pre-Phase 8 Limitations Identified

1. **Direct Incident Creation**: Incidents previously entered directly through `POST /api/v1/incidents` without preserving raw external source event identifiers or deduplication keys.
2. **Missing Source Traceability**: Lacked a dedicated `incoming_signals` table tracking raw payloads, source types, and ingestion status (`ACCEPTED`, `CORRELATED`, `REJECTED`).
3. **Webhook Exposure**: Lacked a dedicated secured webhook endpoint (`/api/v1/ingest/webhook`) with secret validation and idempotency guarantees.
