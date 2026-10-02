# Work Package Execution & Provenance

## 1. Overview

A **Work Package** is the execution instance created when an authorized supervisor approves a `ResolutionPlan`. It aggregates coordinated tasks across multiple teams (e.g. HVAC, Plumbing, Housekeeping, Facilities Management) while maintaining complete linkage to the parent operational event and root-cause hypothesis.

## 2. Work Package Lifecycle

$$\text{PROPOSED PLAN} \xrightarrow{\text{SUPERVISOR APPROVAL}} \text{WORK PACKAGE (IN_PROGRESS)} \xrightarrow{\text{TASK DISPATCH}} \text{VERIFICATION} \xrightarrow{\text{COMPLETED}}$$

## 3. Schema & Model Definition

```json
{
  "id": "wp-1001",
  "resolution_plan_id": "plan-101",
  "incident_id": "OP-112484",
  "title": "Block B Room 204 HVAC Multi-Team Work Package",
  "description": "Inspect drain line, clear shared riser, dry floor, verify room operational state.",
  "total_tasks": 4,
  "completed_tasks": 1,
  "blocked_tasks": 2,
  "participating_teams": [
    "HVAC Specialist Team",
    "Facilities Plumbing Team",
    "Housekeeping & Environmental Services",
    "Facilities Management"
  ],
  "status": "IN_PROGRESS",
  "tenant_id": "default_org"
}
```

## 4. Operational Memory & Learning Integration

Upon completion of a WorkPackage:
- The full operational record (original event, plan, execution sequence, deviations, evidence, verification outcome) is recorded into **Institutional Memory**.
- Plan-level metrics (plans accepted, modified, rejected, tasks added/removed manually) are fed into **Phase 19's Learning System** to refine future resolution recommendations.

## 5. API Endpoints

| Endpoint | Method | Description |
|---|---|---|
| `/api/v1/orchestration/overview` | GET | Orchestration overview & active work packages |
| `/api/v1/orchestration/plans/propose` | POST | Propose resolution plan with task decomposition |
| `/api/v1/orchestration/plans/review` | POST | Supervisor review (`APPROVE_PLAN`, `MODIFY_PLAN`) |
| `/api/v1/orchestration/plans/:id/execute` | POST | Execute plan & dispatch work package tasks |
| `/api/v1/orchestration/work-packages` | GET | List active work packages |
| `/api/v1/orchestration/what-if-plan` | POST | Non-destructive simulation comparing Plan A vs B vs C |
