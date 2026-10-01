# Phase 15 — Live WhatsApp Business Webhook Ingestion Specification

## 1. Overview
The WhatsApp Business Webhook integration (`/api/v1/ingest/whatsapp`) provides a production boundary for ingesting live operational alerts sent via WhatsApp.

```mermaid
sequenceDiagram
    autonumber
    participant Meta as Meta WhatsApp Business API
    participant API as OpsPilot Rust API
    participant DB as SQLite / PostgreSQL Store

    Note over Meta,API: Webhook Setup Verification (GET)
    Meta->>API: GET /api/v1/ingest/whatsapp?hub.mode=subscribe&hub.challenge=XYZ&hub.verify_token=TOKEN
    API->>API: Validate verify_token == WHATSAPP_VERIFY_TOKEN
    API-->>Meta: 200 OK (Body: XYZ)

    Note over Meta,API: Inbound Message Webhook (POST)
    Meta->>API: POST /api/v1/ingest/whatsapp (x-hub-signature-256: sha256=HEX)
    API->>API: 1. Verify HMAC-SHA256 signature using WHATSAPP_APP_SECRET
    API->>API: 2. Extract wamid, sender_phone, text/media attachments
    API->>API: 3. Deduplicate against incoming_signals (source='WHATSAPP', source_event_id=wamid)
    API->>DB: Insert Canonical Signal & Operational Incident
    API-->>Meta: 200 OK (CanonicalSignalResponse)
```

## 2. Security & Signature Verification
- **HMAC-SHA256**: Payload signature verified using `x-hub-signature-256` header and secret `WHATSAPP_APP_SECRET`.
- **Media Attachments**: Normalizes `image`, `document`, and `audio` attachment references into canonical payload structure.
- **Verification Status**:
  - Webhook Endpoint Contract: **VERIFIED**
  - Webhook Signature & Deduplication Engine: **VERIFIED**
  - Live Provider Path with Approved Meta WhatsApp Account: **NOT YET VERIFIED / OBSERVED** (Requires Meta Cloud API deployment credentials).
