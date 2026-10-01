# Ingestion Channel Integration Status Matrix — OpsPilot Phase 14

## Integration Classification

| Channel | Input Type | Ingestion Adapter | Status Category | Evidence / Test |
|---|---|---|---|---|
| **Webhook Endpoint** | HTTP JSON Payload | `POST /api/v1/ingest/webhook` | `VERIFIED` | Passed integration tests |
| **PWA Web Portal** | Text / Voice Entry | `POST /api/v1/incidents` | `VERIFIED` | Tested in Next.js app |
| **Rust CLI** | Terminal Command | `opspilot signal submit` | `VERIFIED` | CLI tool verification |
| **Browser Speech API** | Voice Transcript | Web Speech API | `VERIFIED` / `OBSERVED` | Speech-to-text transcript |
| **Email Ingestion** | IMAP Payload | Email Adapter Service | `DOCUMENTED ONLY` | Fixture / Adapter Contract |
| **IoT Telemetry** | Telemetry Alert | Telemetry Adapter Service | `DOCUMENTED ONLY` | Fixture / Adapter Contract |
| **Server Speech API** | Whisper / Gemini Audio | Audio Stream Adapter | `NOT YET VERIFIED` | Target Provider Contract |
