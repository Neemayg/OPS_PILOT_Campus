# Authoritative Incident Lifecycle & State Machine

## Incident Lifecycle States

```
SUBMITTED → TRIAGED → DISPATCHED → IN_PROGRESS → AWAITING_VERIFICATION → VERIFIED → CLOSED
```

### Auxiliary Lifecycle Transitions:
- `TRIAGED → NEEDS_INFORMATION` (Manager requests details from reporter)
- `IN_PROGRESS → DEVIATION_REVIEW` (Technician reports physical constraint/SOP block)
- `AWAITING_VERIFICATION → REWORK` (Supervisor rejects evidence/work quality)
- `CLOSED → REOPENED` (Recurrence or post-closure failure detected)

## Transition Matrix & Permitted Roles

| State Transition | Triggering Action | Permitted Role(s) | Required Audit Log |
|---|---|---|---|
| `SUBMITTED → TRIAGED` | Confirm priority & team | Triage Manager, Admin | `INCIDENT_TRIAGED` |
| `TRIAGED → DISPATCHED` | Assign technician | Triage Manager, Admin | `TASK_DISPATCHED` |
| `DISPATCHED → IN_PROGRESS` | Safety check & start task | Technician | `TASK_STARTED` |
| `IN_PROGRESS → AWAITING_VERIFICATION` | Complete SOP & upload evidence | Technician | `SUBMITTED_FOR_VERIFICATION` |
| `AWAITING_VERIFICATION → CLOSED` | Verify outcome & approve | Supervisor, Admin | `INCIDENT_CLOSED` |
| `AWAITING_VERIFICATION → REWORK` | Reject evidence | Supervisor, Admin | `REWORK_REQUESTED` |

Every state transition writes an immutable audit record to the `operational_events` table with `actor_id`, `role`, `timestamp`, `previous_state`, and `new_state`.
