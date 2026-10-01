# OpsPilot Phase 18: Operational Optimization & Decision Intelligence

## 1. Executive Overview

Phase 18 evolves OpsPilot from an automated workflow executor to a proactive, decision-intelligent operational core. Building directly on Phase 17's governed automation framework (`DETECT → RECOMMEND → GOVERN → APPROVE → EXECUTE → VERIFY → LEARN`), Phase 18 introduces mathematical operational optimization and structured decision context models to optimize resource assignment, SLA risk mitigation, and operational dispatch under real-world constraints.

## 2. Core Architecture & Concepts

### 2.1 Decision Context Aggregation (`DecisionContext`)
Every decision recommendation assembles a comprehensive 9-dimensional operational snapshot:
1. **Incident Priority**: Current priority classification (P1 to P4).
2. **SLA Target**: Elapsed minutes vs target window based on priority matrix.
3. **Location & Asset Context**: Spatial node IDs, active asset IDs, and recurrence history.
4. **Technician & Team**: Technician schedule, role, current active workload count, and qualification tags.
5. **Workload Snapshot**: Real-time distribution of active tasks across available technicians.
6. **Estimated Resolution Time**: Historical average resolution duration for matching task types.
7. **Operational Risk Level**: Combined score (Low, Medium, High, Critical) calculated from recurrence, asset health, and SLA breach probability.
8. **Policy Authority Requirements**: Level 1 (Auto/Supervisor), Level 2 (Manager), or Level 3 (Executive).
9. **Confidence & Rationale**: Explainable score with factor breakdown.

### 2.2 Routing Optimization Engine
The Routing Optimization Engine evaluates technician assignments using a weighted composite score:
$$\text{Score} = w_{\text{skill}} \cdot S + w_{\text{workload}} \cdot (1 - L) + w_{\text{location}} \cdot P + w_{\text{sla}} \cdot R$$

Where:
- $S \in [0, 1]$: Skill tag match ratio (required skills vs technician qualifications).
- $L = \min(1, \frac{\text{active\_tasks}}{5})$: Workload load factor (penalizes overloaded techs with $\ge 5$ active tasks).
- $P \in \{0.5, 1.0\}$: Proximity match factor.
- $R \in [0, 1]$: SLA risk weighting factor.

### 2.3 SLA Dispatch & What-If Simulation Engine
- **SLA Alert Levels**:
  - `OK` (Remaining SLA $> 120$ min)
  - `WARNING` ($60 < \text{Remaining} \le 120$ min)
  - `CRITICAL` ($0 \le \text{Remaining} \le 60$ min)
  - `BREACHED` ($\text{Remaining} < 0$ min)
- **What-If Engine**: Evaluates hypothetical dispatches (reassignments, task delays, team changes) *in memory* without mutating actual database state, returning simulated SLA remaining time, risk state, and policy governance status.

### 2.4 Human Decision Feedback Loop
Captures operator actions (`ACCEPTED`, `REJECTED`, `MODIFIED`) on AI recommendations. Tracks:
- Selected vs Recommended Technician / Priority
- Human Override Reason
- System Learning Signal update to refine future scoring parameters.

## 3. API Endpoints

| Endpoint | Method | Description |
|---|---|---|
| `/api/v1/decisions/overview` | GET | Operational decision intelligence dashboard summary |
| `/api/v1/decisions/routing` | GET | Active intelligent routing recommendations |
| `/api/v1/decisions/sla-dispatch` | GET | Active SLA breach risk dispatch recommendations |
| `/api/v1/decisions/workload` | GET | Real-time technician workload snapshot |
| `/api/v1/decisions/context/{incident_id}` | GET | Assemble complete decision context for an incident |
| `/api/v1/decisions/routing/{recommendation_id}/record` | POST | Record human decision feedback (`ACCEPTED`, `MODIFIED`) |
| `/api/v1/decisions/what-if` | POST | Run non-mutating simulation scenario |

## 4. Verification & Testing

All 19 Phase 18 integration tests pass cleanly:
- `test_decision_overview_structure`
- `test_list_routing_recommendations`
- `test_list_sla_dispatch_recommendations`
- `test_workload_snapshot`
- `test_decision_context_assembly`
- `test_decision_context_not_found`
- `test_record_routing_decision_accepted`
- `test_record_routing_decision_modified`
- `test_decision_feedback_endpoint`
- `test_routing_recommendation_structure`
- `test_routing_recommendation_idempotency`
- `test_routing_recommendation_workload_preference`
- `test_sla_dispatch_high_risk`
- `test_sla_dispatch_requires_approval_for_reassign`
- `test_dependency_detection_related_incident`
- `test_what_if_reassign_to_team`
- `test_what_if_delay_sla_task`
- `test_what_if_does_not_mutate_incident_state`
- `test_previous_phases_still_operational`
