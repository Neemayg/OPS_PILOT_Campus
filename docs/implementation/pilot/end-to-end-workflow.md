# Pilot End-to-End Operational Workflow

## Operational Journey

```
[Prof. Ananya Sharma] (Reporter)
        ↓ Submit Issue (POST /api/v1/incidents)
[Incident OPS-2026-10234 SUBMITTED]
        ↓ In-App Notification
[Sarah Jenkins] (Triage Manager)
        ↓ Confirm Priority & Dispatch (POST /api/v1/tasks/{id}/assign)
[Task ASSIGNED]
        ↓ Notification to Technician
[Dave Miller] (HVAC Technician)
        ↓ Accept Task (POST /api/v1/tasks/{id}/accept)
[Task ACCEPTED]
        ↓ Safety Confirmation & Start Task (POST /api/v1/tasks/{id}/start)
[Task IN_PROGRESS]
        ↓ Upload Photo Evidence with SHA-256 (POST /api/v1/tasks/{id}/evidence)
[Task AWAITING_VERIFICATION]
        ↓ Notification to Supervisor
[Ravi Kumar] (HVAC Supervisor)
        ↓ Approve Outcome & Separation of Duties Check (POST /api/v1/outcome/{id}/approve)
[Incident CLOSED & Asset AC-204 RECONCILED]
        ↓ Reporter Notification & Learning Engine Update
```

## Immutable Audit Trail
Every step writes a structured record to `audit_events` and `operational_events` with actor ID, role, previous state, new state, and timestamp.
