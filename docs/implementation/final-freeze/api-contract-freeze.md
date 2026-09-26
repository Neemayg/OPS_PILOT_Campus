# OpsPilot — Final API Contract Freeze Specification

## Status: FROZEN

This document establishes the formal API contract freeze for the OpsPilot Authoritative Rust Backend (`services/api`). The contracts declared here match `packages/contracts/openapi/openapi.yaml` and are locked for Founder B PWA integration. No breaking API changes may be introduced without an explicit Architectural Decision Record (ADR) and pre-synchronization with Founder B.

---

## 1. System Endpoints Overview

```
Base URL: http://localhost:8000 (Development / Demo default)
API Prefix: /api/v1
Format: JSON (application/json)
```

| HTTP Method | Endpoint Path | Description | Access Gate / Prerequisites |
| :--- | :--- | :--- | :--- |
| `GET` | `/health` | Core system & backend status | Public |
| `POST` | `/api/v1/incidents` | Create operational incident | Public / Signal Input |
| `GET` | `/api/v1/incidents` | List operational incidents | Public / Filterable |
| `GET` | `/api/v1/incidents/{id}` | Inspect specific incident | Public |
| `POST` | `/api/v1/incidents/{id}/understand` | Trigger Gemini signal understanding | Incident ID exists |
| `GET` | `/api/v1/incidents/{id}/understand` | Retrieve latest understanding | Understanding exists |
| `POST` | `/api/v1/incidents/{id}/context` | Assemble OKF operational context | Understanding exists |
| `GET` | `/api/v1/incidents/{id}/context` | Retrieve latest context bundle | Context exists |
| `POST` | `/api/v1/incidents/{id}/decision` | Evaluate Laya operational decision | Context exists |
| `GET` | `/api/v1/incidents/{id}/decision` | Retrieve latest decision | Decision exists |
| `POST` | `/api/v1/incidents/{id}/policy-evaluation`| Run Policy Engine evaluation | Decision exists |
| `GET` | `/api/v1/incidents/{id}/policy-evaluation` | Retrieve latest policy evaluation | Policy evaluation exists |
| `POST` | `/api/v1/incidents/{id}/task` | Create policy-gated task | Policy evaluation exists |
| `GET` | `/api/v1/tasks` | List operational tasks | Filterable |
| `GET` | `/api/v1/tasks/{id}` | Inspect task & traceability chain | Task exists |
| `POST` | `/api/v1/tasks/{id}/approve` | Supervisor task approval | Requires Supervisor Authority |
| `POST` | `/api/v1/tasks/{id}/assign` | Technician task assignment | Task `open` state |
| `POST | `/api/v1/tasks/{id}/start` | Start task execution | Assigned Technician |
| `POST` | `/api/v1/tasks/{id}/complete` | Complete task execution | Task `in_progress` state |
| `POST` | `/api/v1/tasks/{id}/evidence` | Upload task evidence | Task exists |
| `GET` | `/api/v1/tasks/{id}/evidence` | List task evidence | Task exists |
| `GET` | `/api/v1/evidence/{id}` | Inspect specific evidence | Evidence exists |
| `POST` | `/api/v1/tasks/{id}/verification` | Evaluate Verification Engine | Evidence exists |
| `POST` | `/api/v1/tasks/{id}/verify` | Supervisor verification signoff | Requires Supervisor Authority |
| `POST` | `/api/v1/tasks/{id}/rework` | Request task rework | Requires Supervisor Authority |
| `GET` | `/api/v1/incidents/{id}/replay` | Audit Replay Timeline | Incident exists |
| `GET` | `/api/v1/incidents/{id}/outcome` | Verified Incident Outcome | Verified Outcome exists |
| `GET` | `/api/v1/tasks/{id}/outcome` | Verified Task Outcome | Verified Outcome exists |
| `GET` | `/api/v1/metrics/operations` | Operations Metrics | Filterable |
| `GET` | `/api/v1/memory/asset/{id}` | Asset Operational Memory | Asset ID exists |
| `GET` | `/api/v1/memory/location/{id}` | Location Operational Memory | Location ID exists |
| `GET` | `/api/v1/memory/technician/{id}` | Technician Operational Memory | Technician ID exists |
| `GET` | `/api/v1/memory/recurrence/{incident_id}` | Recurrence Check | Incident exists |
| `POST` | `/api/v1/demo/reset` | Safe Demo Environment Reset | Demo / Dev Mode |

---

## 2. Standardized Error Mapping
- `400 Bad Request`: Invalid input (e.g. empty `raw_signal`).
- `403 Forbidden`: Unauthorized actor attempting gated operation (`UNAUTHORIZED_ACTOR`).
- `404 Not Found`: Entity missing (`INCIDENT_NOT_FOUND`, `TASK_NOT_FOUND`).
- `409 Conflict`: Invalid state transition (`INVALID_TASK_STATE`, `VERIFICATION_FAILED`).
- `422 Unprocessable`: Prerequisite missing (`MISSING_CONTEXT_PREREQUISITE`).
- `503 Service Unavailable`: Backend or dependency error.
