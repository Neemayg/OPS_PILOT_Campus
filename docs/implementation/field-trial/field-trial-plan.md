# Customer Field Trial 1 Execution Plan — OpsPilot Phase 14

## Executive Summary
Phase 14 conducts **Customer Field Trial 1**, evaluating OpsPilot's real-world signal intake layer under controlled staging operational conditions.

## Objective
Empirically validate whether OpsPilot reliably transforms incoming real-world signals into useful, governed operational incidents without manual triage overhead or data loss.

## Signal Intake Pipeline under Validation

```
[ External Signal ] ──> [ Secure Ingestion ] ──> [ Canonical Signal ] ──> [ Gemini Understand ]
                                                                                │
[ Task / Workflow ] <── [ Incident Creation ] <── [ Deduplication / Resolution ] <──┘
```

## Key Observation Window & Scope
- **Trial Observation Period**: 14 Days.
- **Target Organization Context**: Campus Operations (`org-demo` & `org-acme`).
- **Exercised Ingestion Channels**: Live Webhooks, Web PWA Portal, Voice Transcript Intake, CLI Control Plane.
- **Simulated Channels**: Email IMAP Adapter, IoT Sensor Telemetry.
