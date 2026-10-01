# Phase 15 — Live Customer Email Ingestion Specification

## 1. Overview
The Live Email Ingestion pipeline converts customer operational emails into canonical incoming signals and incidents (`/api/v1/ingest/email`).

```mermaid
graph LR
    Email["Customer Inbound Email"] --> EmailAdapter["Email Ingestion Endpoint (/api/v1/ingest/email)"]
    EmailAdapter --> DedupeCheck{"Idempotent Check (Message-ID)"}
    DedupeCheck -- Duplicate --> ReturnDedup["Return Canonical Signal (deduplicated: true)"]
    DedupeCheck -- New Signal --> Normalize["Sanitize Content & Normalize Payload"]
    Normalize --> CanonicalSignal["Insert incoming_signals (status: ACCEPTED)"]
    CanonicalSignal --> Incident["Create Operational Incident (status: reported)"]
    Incident --> DomainEvent["Emit IncidentCreated Domain Event"]
```

## 2. Ingestion Rules & Data Invariants
1. **Preserved Fields**:
   - `message_id`: RFC 2822 Message-ID (used for idempotent deduplication)
   - `sender`: Email address of reporter
   - `recipient`: Inbound ops mailbox address
   - `subject`: Email subject header
   - `body_text` & `body_html`: Full message content
   - `attachments`: File name, MIME content type, size bytes, SHA-256 hash.
2. **Untrusted Input Invariant**:
   - Email text is parsed as untrusted raw input.
   - Text content **CANNOT** elevate policy permissions or bypass human approval requirements.
3. **Idempotency**:
   - Duplicate submissions with identical `message_id` return `200 OK` with `deduplicated: true` and the existing `incident_id`.
