# Canonical Incident Fusion & Event Clustering Models

## 1. Executive Summary

Phase 20 introduces the canonical **Fused Incident** payload model and **Event Cluster** domain model to unify multi-channel operational signals into a single authoritative operational incident while preserving raw source provenance.

## 2. Fused Incident Model Schema

```json
{
  "id": "fused-1001",
  "primary_incident_id": "OP-112484",
  "fused_title": "Fused Multi-Channel Operational Incident: Block B HVAC Leakage",
  "fused_description": "Unified operational event fused from 3 independent signals across WhatsApp, Email, and IoT telemetry.",
  "affected_asset_id": "AST-HVAC-204",
  "location_id": "LOC-ROOM-204",
  "priority": "P1",
  "status": "FUSED",
  "signal_count": 3,
  "source_channels": ["whatsapp", "email", "iot"],
  "source_signals": [
    {
      "signal_id": "sig-wa-101",
      "channel": "whatsapp",
      "sender": "+91 9876543210",
      "raw_content": "Block B room 204 AC leaking.",
      "normalized_summary": "AC water leakage in Room 204",
      "timestamp": "2026-10-02T00:04:00Z"
    },
    {
      "signal_id": "sig-email-102",
      "channel": "email",
      "sender": "facilities@campus.edu",
      "raw_content": "Water leaking near AC-204.",
      "normalized_summary": "AC-204 water leakage report",
      "timestamp": "2026-10-02T00:09:00Z"
    }
  ],
  "correlation_confidence": 0.93,
  "governance_status": "AUTO_FUSED",
  "tenant_id": "default_org"
}
```

## 3. Event Clusters & Root-Cause Hypotheses

An **Event Cluster** groups correlated operational incidents sharing a common physical location or subsystem (e.g. `BLOCK B HVAC EVENT`).

### Root-Cause Hypothesis Example
- **Title**: Shared HVAC Condensate Drain Blockage in Block B
- **Rationale**: Multiple independent user reports and IoT telemetry in Room 204 & 205 share a single physical condensate line.
- **Evidence**:
  - IoT Sensor #HUM-204 humidity spike (+45% in 10 mins)
  - WhatsApp user report
  - Email facility manager report
- **Verification Rule**: Hypotheses are explicitly marked as requiring independent technician verification before taking destructive maintenance action.

## 4. API Endpoints

| Endpoint | Method | Description |
|---|---|---|
| `/api/v1/correlation/overview` | GET | Cross-signal correlation dashboard & clusters |
| `/api/v1/correlation/evaluate` | POST | Evaluate correlation score between two signals |
| `/api/v1/correlation/fuse` | POST | Create canonical fused incident from source signals |
| `/api/v1/correlation/review` | POST | Human review action (`APPROVE_MERGE`, `REJECT_MERGE`) |
| `/api/v1/correlation/clusters` | GET | Active operational event clusters |
| `/api/v1/correlation/clusters/:id/hypothesis` | POST | Propose explainable root-cause hypothesis |
| `/api/v1/correlation/timeline/:incident_id` | GET | Chronological provenance timeline |
| `/api/v1/correlation/what-if` | POST | Non-destructive simulation of candidate fusion |
| `/api/v1/correlation/metrics` | GET | Correlation precision & duplicate reduction metrics |
