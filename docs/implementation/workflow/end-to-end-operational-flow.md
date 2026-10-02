# End-to-End Operational Workflow Architecture

## 1. Canonical Operational Lifecycle

```text
PERSON REPORTS ISSUE (Reporter)
        ↓
INCIDENT CREATED (Backend tracking ID: OPS-2026-XXXXX)
        ↓
TRIAGE / MANAGER REVIEW (Manager Queue)
        ↓
PRIORITY + CATEGORY + LOCATION CONFIRMED
        ↓
TASK ASSIGNMENT & DISPATCH (Technician Notification)
        ↓
TECHNICIAN ACCEPTS & STARTS TASK
        ↓
PHYSICAL SAFETY CONFIRMATION (e.g. MCB De-energize)
        ↓
WORK EXECUTION & EVIDENCE UPLOAD (Photo / Telemetry / SHA256)
        ↓
SUPERVISOR VERIFICATION DOSSIER REVIEW
        ↓
DETERMINISTIC CRITERIA VERIFIED (Pass / Rework)
        ↓
INCIDENT CLOSED & OPERATIONAL MEMORY UPDATED
        ↓
REPORTER NOTIFIED & RESOLUTION CONFIRMED
```

## 2. Dynamic Status Mapping
State transitions are validated in `services/api/src/workflow/task_service.rs` and `outcome_verification_service.rs`. Invalid transitions (e.g. `NEW -> COMPLETED` without starting or evidence) are rejected with HTTP 422 Unprocessable Entity.
