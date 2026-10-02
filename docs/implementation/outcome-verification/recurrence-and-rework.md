# Recurrence & Rework Architecture (Phase 26)

## 1. Recurrence Detection Engine
OpsPilot links closed incidents with new telemetry anomalies or user reports occurring on the same asset within a configurable 48-hour observation window.

Exposes explicit provenance:
`Previous Incident → Intervention → Verified Outcome → Recurrence Signal`

## 2. Rework Workflow
When verification fails or a supervisor rejects closure:
1. `request_rework` records a structured rework request in `rework_requests`.
2. Asset state remains `DEGRADED`.
3. Work package tasks are flagged for re-inspection without creating duplicate task engines.
