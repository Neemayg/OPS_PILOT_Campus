# OpsPilot Ingested Signal AI Integration

## 1. Unified Operational AI Loop

Ingested external signals feed directly into the unified Gemini & Laya pipeline:

```text
External Webhook Signal (`sig-8f2a1b9c`)
                 │
                 ▼
Operational Incident Created (`OP-849201`)
                 │
                 ▼
Gemini Understanding (`POST /api/v1/incidents/OP-849201/understand`)
  └── Interprets external signal text, extracts location/asset candidates
                 │
                 ▼
OKF Context Synthesis (`POST /api/v1/incidents/OP-849201/context`)
  └── Assembles graph context and historical maintenance records
                 │
                 ▼
Laya Decision Proposal (`POST /api/v1/incidents/OP-849201/decision`)
  └── Recommends priority, team routing, approval flags
                 │
                 ▼
Policy Engine Governance (`POST /api/v1/incidents/OP-849201/policy-evaluation`)
  └── Enforces deterministic policy rules
```
