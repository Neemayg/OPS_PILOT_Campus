# OpsPilot Context Intelligence Gap Analysis

## 1. Identified Context & Graph Gaps

| Feature Area | Baseline State | Phase 6 Enhanced Target State |
| :--- | :--- | :--- |
| **Entity Resolution** | Returns single `ResolvedEntity` option or `None`. | Supports `RESOLVED`, `AMBIGUOUS` (multiple candidate entities), and `UNRESOLVED` states with candidate list. |
| **Database History Query** | Uses static sample history arrays in `context_builder.rs`. | Queries `incidents`, `tasks`, and `outcomes` tables for real historical records on target asset/location. |
| **Recurrence Detection** | Manual / missing. | Surfaces recurrence alerts when multiple past incidents affect the same asset/location within a timeframe. |
| **Layered Context Structuring** | Single JSON payload object. | Structured into 6 distinct layers (`Immediate`, `Operational`, `Historical`, `Procedural`, `Organizational`, `Uncertainty`). |
| **Provenance Tracking** | Generic provenance label. | Precise provenance tracking (`OKF_REGISTRY`, `DATABASE_HISTORY`, `GEMINI_PERCEPTION`). |

---

## 2. Architectural Boundary Guard

- The context layer produces richer situation bundles for Laya and the Policy Engine.
- The context engine does **not** bypass policy rules or execute domain actions directly.
