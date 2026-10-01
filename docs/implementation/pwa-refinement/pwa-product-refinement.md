# OpsPilot PWA Product Refinement & Operational Experience

## 1. Product Experience Architecture

OpsPilot is engineered around the complete **Physical World Operational Loop**:

```text
  Signal Ingestion ──> AI Understanding ──> Context Assembly
                                                   │
  Audit Replay <── Verification & Signoff <── Laya Decision
       │                                           │
  Metrics & Memory <── Execution Outcome <── Policy Engine
```

Every screen is designed to answer three operational questions immediately:
1. **What is happening?** — Real-time operational state from Rust Core.
2. **Why does it matter?** — Resolved context, asset risk, and deterministic governance.
3. **What can I do next?** — Explicit operational next actions (dispatch, start, capture evidence, verify, approve).

---

## 2. Server Authority & Mode Transparency

- **Server-Authoritative State**: State transitions (`NEW` -> `IN_PROGRESS` -> `COMPLETED` -> `VERIFIED`) are executed on the Rust server via Axum endpoints.
- **Mode Transparency**: The topbar header dynamically displays `LIVE BACKEND` (green dot) or `DEMO FALLBACK` (amber dot) so operators are never misled about their network connection mode.
- **Zero Fabricated Metrics**: KPIs reflect actual measurements from `MetricsApi.getOperations()`, maintaining strict differentiation between `0` (measured zero) and `insufficient_data`.
