# OpsPilot — Founder B PWA Integration Contract

## Status: FROZEN & READY FOR FRONTEND INTEGRATION

This contract provides Founder B with everything needed to build the Next.js PWA UI against the frozen OpsPilot Rust backend.

---

## 1. Connection & Environment Setup
- **Backend Base URL**: `http://localhost:8000`
- **Content Type**: `application/json`
- **Demo Reset Endpoint**: `POST /api/v1/demo/reset`

---

## 2. PWA Feature Mapping Matrix

| Role / Feature | Backend API Endpoints | Request Payload Example | Response Data Key | Status |
| :--- | :--- | :--- | :--- | :--- |
| **Reporter View** (Signal Submission) | `POST /api/v1/incidents` | `{"raw_signal": "AC leak room 204", "location_id": "LOC-ROOM-204"}` | `id`, `status` | **READY** |
| **Dispatcher / Supervisor Dashboard** | `GET /api/v1/incidents`, `GET /api/v1/tasks` | Query params (`status=pending_approval`) | `Vec<TaskResponse>` | **READY** |
| **AI Understanding & Context View** | `POST /api/v1/incidents/{id}/understand`, `/context` | Empty body | `summary`, `resolved_entities` | **READY** |
| **Decision & Policy Evaluation View** | `POST /api/v1/incidents/{id}/decision`, `/policy-evaluation` | Empty body | `recommendation`, `rule_trace` | **READY** |
| **Supervisor Task Approval** | `POST /api/v1/tasks/{id}/approve` | `{"comments": "Approved"}` | `status: "open"` | **READY** |
| **Technician Work Queue** | `GET /api/v1/tasks?assigned_to=tech-hvac-01` | Query string | `Vec<TaskResponse>` | **READY** |
| **Technician Start / Complete Task** | `POST /api/v1/tasks/{id}/start`, `/complete` | Header `X-Actor-ID: tech-hvac-01` | `status` | **READY** |
| **Evidence Photo & Checklist Upload** | `POST /api/v1/tasks/{id}/evidence` | `{"evidence_type": "PHOTO", "file_bytes_base64": "...", "metadata": {...}}` | `id`, `analysis` | **READY** |
| **Supervisor Verification Signoff** | `POST /api/v1/tasks/{id}/verify` | `{"comments": "Verified"}` | `status: "verified"` | **READY** |
| **Incident Replay Timeline** | `GET /api/v1/incidents/{id}/replay` | Empty query | `events`, `duration_summary` | **READY** |
| **Verified Outcome Summary Card** | `GET /api/v1/incidents/{id}/outcome` | Empty query | `resolution_duration_seconds` | **READY** |
| **Operations Metrics Dashboard** | `GET /api/v1/metrics/operations` | Query params | `mtta`, `mttr`, `verified_closure_rate` | **READY** |

---

## 3. Frontend Integration Guidelines
- **Polling & Refresh**: Poll `GET /api/v1/tasks/{id}` or re-query `GET /api/v1/incidents/{id}/replay` upon completing state transitions to update UI state.
- **State Validation**: Render backend statuses (`open`, `assigned`, `in_progress`, `awaiting_verification`, `verified`, `resolved`). The PWA MUST NOT compute status locally.
- **Error Handling**: Map standard HTTP error codes (`403` -> "Permission Denied", `409` -> "Invalid Action", `422` -> "Context Missing").
