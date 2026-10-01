# Operational Optimization & Decision Models

## Overview

OpsPilot's Phase 18 Operational Decision Model combines real-world operational constraints (technician workload, skills, SLA windows, location proximity, historical resolution metrics, and asset risk) to produce deterministic routing recommendations, SLA dispatch interventions, and what-if simulation outputs.

## Decision Context Structure

```json
{
  "incident_id": "inc-1001",
  "priority": "P1",
  "sla_remaining_minutes": 45,
  "asset_id": "hvac-compressor-09",
  "location_node": "BLD-A-FL3",
  "historical_resolution_mins": 90,
  "recurrence_count_30d": 3,
  "operational_risk": "HIGH",
  "technician_candidates": [
    {
      "user_id": "tech-ravi-01",
      "name": "Ravi Kumar",
      "role": "TECHNICIAN",
      "active_task_count": 2,
      "skill_tags": ["HVAC", "ELECTRICAL"],
      "workload_status": "NORMAL"
    }
  ]
}
```

## What-If Simulation Scenarios

1. **Reassign Technician**: Evaluates target technician qualification, current active load, and projected SLA impact.
2. **Delay SLA Task**: Simulates the effect of delaying a task by `N` minutes on SLA compliance (calculating whether it triggers a CRITICAL or BREACHED alert).
3. **Escalate Team**: Evaluates team reassignment under policy governance requirements.

## Implementation Details

All models are implemented in:
- Domain Models: [services/api/src/domain/decision_intelligence.rs](file:///Users/neemaysmac/Desktop/_OPS_PILOT/services/api/src/domain/decision_intelligence.rs)
- Service Engine: [services/api/src/workflow/decision_intelligence_service.rs](file:///Users/neemaysmac/Desktop/_OPS_PILOT/services/api/src/workflow/decision_intelligence_service.rs)
- HTTP Handlers: [services/api/src/http/handlers/decision_intelligence.rs](file:///Users/neemaysmac/Desktop/_OPS_PILOT/services/api/src/http/handlers/decision_intelligence.rs)
