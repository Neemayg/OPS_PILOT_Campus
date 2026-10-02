# Phase 24 — Preventive Maintenance Planning & Fleet Optimization Architecture

## 1. Executive Summary
Phase 24 scales OpsPilot from asset-level failure forecasting (Phase 23) into **organization-wide preventive maintenance planning & fleet portfolio optimization**.

The objective is to answer:
> *"Given the current condition of all relevant assets, what preventive work should be prioritized, when should it happen, who should perform it, and what operational constraints must be considered?"*

## 2. Core Architecture Pipeline

```mermaid
flowchart TD
    A[Organization Asset Portfolio] --> B[Asset Prioritization & Maintenance Queue]
    B --> C[Spatial Location Batching Engine]
    C --> D[Maintenance Window & Team Capacity Constraints]
    D --> E[Canonical Maintenance Plan Generation]
    E --> F[Planning Strategy Optimizer (RISK_FIRST / BATCH_BY_LOCATION)]
    F --> G[What-If Strategy Simulation]
    G --> H[Governed Plan Review (POL-201 Compliance)]
    H -->|Approved| I[Resolution Orchestration Engine]
    I --> J[Multi-Team Work Package & Tasks]
    J --> K[Execution, Evidence & Verification]
    K --> L[Institutional Memory & Learning Feedback]
```

## 3. Key Components

### 3.1 MaintenancePlan & Prioritization Queue
- Prioritizes candidate assets based on failure risk state, recurrence frequency, recent telemetry anomalies, operational criticality, overdue state, and SLA consequences.
- Exposes explicit contributing evidence for every queued candidate item.

### 3.2 Spatial Location Batching
- Identifies spatial grouping opportunities (e.g. Block B HVAC: AC-204 + AC-205 + Shared Drain).
- Replaces multiple separate technician visits with single consolidated visits, reducing technician travel overhead and tenant disruption while quantifying labor hours saved.

### 3.3 Maintenance Window Constraints & Team Capacity
- Respects preferred windows (e.g., Saturday 08:00–12:00) vs restricted windows (e.g., Weekdays 09:00–16:00 during tenant occupancy).
- Integrates technician availability and skill requirements without silent reassignment.

### 3.4 Planning Strategies & What-If Simulation
- Strategies: `RISK_FIRST`, `SLA_FIRST`, `MINIMUM_DISRUPTION`, `WORKLOAD_BALANCED`, `BATCH_BY_LOCATION`.
- What-If simulation compares strategies on labor hours, workload index, SLA risk, and disruption levels in a non-destructive manner.

### 3.5 Governed Plan Review & Work Package Dispatch
- Plan actions: `APPROVE`, `MODIFY`, `REJECT`.
- Upon supervisor approval, automatically triggers the Orchestration Engine (`orchestration_service.rs`) to convert the approved `MaintenancePlan` into a multi-team `WorkPackage` and actionable `Tasks`.

## 4. Invariants
1. **Explainable Prioritization**: No arbitrary ranking scores; every queue item displays its explicit contributing evidence.
2. **Governed Execution**: AI proposes plans, but plans require supervisor approval and policy compliance before dispatching work packages.
3. **Architecture Reuse**: Integrates directly with Phase 21 Orchestration, Phase 18 Decision Intelligence, and Phase 19 Learning systems without creating parallel task engines.
