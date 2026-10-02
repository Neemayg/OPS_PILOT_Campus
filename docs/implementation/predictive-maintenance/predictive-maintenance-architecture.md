# Phase 23 — Predictive Maintenance & Failure Forecasting Architecture

## 1. Executive Summary
Phase 23 transitions OpsPilot from anomaly detection to **predictive intelligence and evidence-backed preventive failure forecasting**.

By combining continuous telemetry observations with historical incident patterns, maintenance records, sensor health evaluations, and policy governance rules, OpsPilot identifies emerging operational risks before catastrophic failure occurs.

## 2. Core Architecture Pipeline

```mermaid
flowchart TD
    A[Telemetry / Incident Pattern] --> B[Sensor Quality Filter]
    B --> C[Deterministic Trend Analysis]
    C --> D[Asset Health Model]
    D --> E[Explainable Failure Risk Signal]
    E --> F[Governed Preventive Recommendation]
    F --> G[POL-201 Policy Engine Check]
    G --> H[Approval / Dispatch]
    H --> I[Work Package & Task Execution]
    I --> J[Evidence & Verification]
    J --> K[Institutional Memory & Learning Loop]
```

## 3. Key Components

### 3.1 Explainable Asset Health Model
- Combines current operational state, active anomalies, telemetry trend slope, historical incident frequency, time since last maintenance, and verification history.
- Exposes:
  - `current_health_state`: `HEALTHY`, `DEGRADED`, `AT_RISK`, `CRITICAL`
  - `contributing_factors`: Clear textual explanations of contributing drivers
  - `confidence_level`: `HIGH_CONFIDENCE`, `MEDIUM_CONFIDENCE`, `LOW_CONFIDENCE`, `INSUFFICIENT_DATA`

### 3.2 Telemetry Trend Analysis & Sensor Quality Filtering
- Discards invalid telemetry (`MISSING_HEARTBEAT`, `OUT_OF_BOUNDS`) from trend calculations to avoid false predictions.
- Supports slope calculation, baseline offset, sustained anomaly duration, and directional classification (`STABLE`, `INCREMENTAL_DRIFT`, `RAPID_DEGRADATION`).

### 3.3 Failure Horizons
- `IMMEDIATE`: High probability of imminent failure (0–24h)
- `NEAR_TERM`: Moderate degradation expected within 1–7 days
- `WATCH`: Low-level drift to monitor
- `NO_SIGNIFICANT_RISK`: Operational baseline normal
- `INSUFFICIENT_DATA`: Explicitly returned when historical evidence is below minimum sample thresholds. Never invents numeric failure dates.

### 3.4 Governed Recommendations & What-If Simulation
- Proposals include affected asset, evidence, reasoning, urgency, expected consequence, required team/skill, and policy permissibility.
- Non-destructive simulation compares `DO_NOTHING` vs `INSPECT` vs `PREVENTIVE_ACTION` with zero database state mutations.

## 4. Operational Invariants
1. **No Unsupported Predictions**: Data quality and sample size are verified before outputting confidence levels.
2. **Strict Policy Governance**: No recommendation executes or dispatches without passing policy rules or human supervisor approval.
3. **Idempotency**: Identical telemetry signals do not create duplicate risk signals or recommendations.
