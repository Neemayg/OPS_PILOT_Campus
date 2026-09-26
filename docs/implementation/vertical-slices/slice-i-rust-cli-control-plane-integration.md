# Slice I — Rust CLI Control Plane + Full System Integration

## Executive Summary
Slice I exposes the authoritative OpsPilot Rust backend (`services/api`) through a polished, high-performance Rust CLI (`tools/cli`). It validates the complete operational causal loop (Incident → Gemini Understanding → Context → Laya Decision → Policy → Task Execution → Evidence → Verification → Outcome → Replay & Metrics) end-to-end from a unified terminal control plane.

Both the Next.js PWA and the Rust CLI interact with the exact same Rust HTTP API contracts. The CLI contains ZERO business logic, ZERO direct database connections, and ZERO direct AI provider integrations.

---

## 1. CLI Architecture & Design Principles

```
PWA (Next.js) ───────┐
                      ↓
                  RUST API (`services/api`)
                      ↑
CLI (`tools/cli`) ────┘
```

- **Client/Control Plane Architecture**: `tools/cli` functions purely as an HTTP client and terminal UI presenter.
- **Configurable Backend Endpoint**: Reads `OPSPILOT_API_URL` (or `API_BASE_URL`), defaulting to `http://localhost:8000`.
- **Output Dual-Mode**:
  - Default: Human-readable, visually structured terminal layout with table key-value pairs, section dividers, and unicode status indicators.
  - `--json`: Faithfully formats raw JSON response structures matching backend OpenAPI contracts.
- **Backend Error Mapping**: Converts HTTP status codes to user-friendly messages:
  - `404` → `Not found (404)`
  - `403` → `Permission denied / Unauthorized (403)`
  - `422` → `Prerequisite missing or unprocessable input (422)`
  - `409` → `Conflict / Invalid state transition (409)`
  - `503` → `Backend dependency unavailable (503)`

---

## 2. CLI Command Tree

- `opspilot status` — System health check (`GET /health`)
- `opspilot incident list` — List recent operational incidents (`GET /api/v1/incidents`)
- `opspilot incident inspect <incident-id>` — Detail incident view (`GET /api/v1/incidents/{id}`)
- `opspilot incident understand <incident-id>` — Trigger Gemini understanding (`POST /api/v1/incidents/{id}/understand`)
- `opspilot context show <incident-id>` — View OKF Context bundle (`GET /api/v1/incidents/{id}/context`)
- `opspilot decision show <incident-id>` — View Laya decision recommendation (`GET /api/v1/incidents/{id}/decision`)
- `opspilot policy show <incident-id>` — Display Policy Engine rule trace (`GET /api/v1/incidents/{id}/policy-evaluation`)
- `opspilot task list` — List operational tasks (`GET /api/v1/tasks`)
- `opspilot task inspect <task-id>` — Detailed task view (`GET /api/v1/tasks/{id}`)
- `opspilot task approve <task-id> [--comments <text>]` — Approve pending task (`POST /api/v1/tasks/{id}/approve`)
- `opspilot task assign <task-id> --to <assignee-id>` — Assign task (`POST /api/v1/tasks/{id}/assign`)
- `opspilot task start <task-id> [--by <actor-id>]` — Mark task in progress (`POST /api/v1/tasks/{id}/start`)
- `opspilot task complete <task-id> [--by <actor-id>]` — Complete task for verification (`POST /api/v1/tasks/{id}/complete`)
- `opspilot evidence list <task-id>` — List evidence attached to task (`GET /api/v1/tasks/{id}/evidence`)
- `opspilot verification show <task-id>` — Evaluate & view verification status (`GET /api/v1/tasks/{id}/verification`)
- `opspilot outcome show <incident-id>` — Display immutable Outcome record (`GET /api/v1/incidents/{id}/outcome`)
- `opspilot replay <incident-id>` — Primary showcase command: Full audit timeline replay (`GET /api/v1/incidents/{id}/replay`)
- `opspilot memory asset <asset-id>` — Operational memory for asset (`GET /api/v1/memory/asset/{id}`)
- `opspilot memory location <location-id>` — Operational memory for location (`GET /api/v1/memory/location/{id}`)
- `opspilot memory technician <technician-id>` — Operational memory for technician (`GET /api/v1/memory/technician/{id}`)
- `opspilot metrics` — Operations metrics (MTTA, MTTR, First-Time-Right, Verified Closure) (`GET /api/v1/metrics/operations`)
- `opspilot demo` — Executes canonical end-to-end automated demo flow across all 13 stages.

---

## 3. Full System Integration Verification

The full causal chain was tested end-to-end against the authoritative Rust backend without browser intervention:

```
Incident Creation (OP-XXXXXX)
   ↓
Gemini Signal Understanding
   ↓
Context Assembly (OKF v1.0.0)
   ↓
Laya Operational Decision
   ↓
Deterministic Policy Governance Evaluation
   ↓
Task Execution (Creation → Approval → Assignment → Start → Complete)
   ↓
Field Evidence Submission
   ↓
Deterministic Verification Engine Signoff
   ↓
Durable Outcome Recording (OUT-XXXXXX)
   ↓
Immutable Audit Replay Timeline & Operations Metrics
```

---

## 4. Definition of Done Checklist

- [x] Rust CLI has coherent command tree matching backend APIs.
- [x] API client layer `ApiClient` handles HTTP requests and errors cleanly.
- [x] Backend is sole authority for state transitions and business rules.
- [x] CLI never touches database directly.
- [x] CLI never calls Gemini or Laya directly.
- [x] Dual output modes (Human readable & `--json`) implemented.
- [x] `opspilot replay` renders full chronological lifecycle trace.
- [x] `opspilot demo` runs automated end-to-end execution.
- [x] All 28 Rust tests pass across `services/api` (26) and `tools/cli` (2).
- [x] Documentation updated.
- [x] No Git commit/push performed.
