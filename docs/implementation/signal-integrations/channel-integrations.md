# Channel Integrations Specification — OpsPilot Phase 13

## Implemented Channel Matrix

### 1. PWA / Web Portal Channel
- **Endpoint**: `POST /api/v1/incidents` / PWA Report UI (`/app/incidents/report`).
- **Category**: `LIVE INTEGRATION` (`VERIFIED`).
- **Capabilities**: Multilingual text entry, natural language processing, client-side speech input integration.

### 2. Rust CLI Control Plane
- **Command**: `opspilot signal submit --source CLI --content "AC leaking"`
- **Category**: `LIVE INTEGRATION` (`VERIFIED`).
- **Capabilities**: Direct control-plane intake, status query (`opspilot signal list`).

### 3. Webhook Channel
- **Endpoint**: `POST /api/v1/ingest/webhook`
- **Category**: `LIVE INTEGRATION` (`VERIFIED`).
- **Capabilities**: External JSON payload ingestion, `x-source-secret` signature verification, deduplication on `(source, source_event_id)`.

### 4. Email Ingestion Adapter
- **Adapter**: IMAP / SMTP Email Ingestion Service Adapter.
- **Category**: `SIMULATED / FIXTURE INPUT`.
- **Capabilities**: Parses subject as issue title and body as raw signal content.

### 5. Voice / Speech Ingestion Channel
- **Adapter**: Web Speech API Browser Integration & Server Transcription Boundary.
- **Category**: `LIVE / OBSERVED` (`VERIFIED`).
- **Capabilities**: Speech-to-text transcript normalization to canonical signal payload.

### 6. IoT Telemetry Channel
- **Adapter**: Sensor Event Telemetry Adapter.
- **Category**: `SIMULATED / FIXTURE INPUT`.
- **Capabilities**: Maps sensor threshold alerts (`temp > 30C`) to canonical operational signals.
