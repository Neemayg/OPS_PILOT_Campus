# Signal Ingestion Architecture — OpsPilot Phase 13

## Executive Summary
Phase 13 evolves OpsPilot from manual incident creation into a provider-agnostic operational signal intake layer:

```
[ Real-World Signal ] ──> [ Ingest & Authenticate ] ──> [ Normalization Stage ]
                                                               │
[ Operational Memory ] <── [ Incident Closed Loop ] <── [ Entity Resolution & Deduplication ] <── [ Gemini AI Understand ]
```

## Supported Channels & Ingestion Status

| Channel | Input Type | Ingestion Adapter | Status / Category |
|---|---|---|---|
| **PWA Web Portal** | Text / Voice / Form | Signal API (`POST /api/v1/incidents`) | `LIVE INTEGRATION` (`VERIFIED`) |
| **Rust CLI** | Terminal command | `opspilot signal submit` | `LIVE INTEGRATION` (`VERIFIED`) |
| **Webhook Endpoint** | JSON Payload | `POST /api/v1/ingest/webhook` | `LIVE INTEGRATION` (`VERIFIED`) |
| **Email Gateway** | Simulated IMAP / SMTP | Email Ingestion Adapter | `SIMULATED / FIXTURE INPUT` |
| **Voice / Speech** | Audio / Speech-to-Text | Browser Web Speech API | `LIVE / OBSERVED` (`VERIFIED`) |
| **IoT Telemetry** | Telemetry JSON Payload | Sensor Ingestion Adapter | `SIMULATED / FIXTURE INPUT` |

## Core Architectural Invariants
1. **Raw Content Preservation**: Original signal content is stored immutably in `raw_content`.
2. **Canonical Data Representation**: All channels produce the canonical `IncomingSignalRow` schema.
3. **AI Proposal Boundary**: Gemini extracts structured understanding proposals (`IncidentType`, `LocationCandidate`, `AssetCandidate`), but the Rust core remains authoritative for incident creation and state transitions.
