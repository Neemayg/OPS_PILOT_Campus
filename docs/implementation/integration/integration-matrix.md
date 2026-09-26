# OPSPILOT — FRONTEND ↔ BACKEND CONTRACT MATRIX

**Source of Truth:** `packages/contracts/openapi/openapi.yaml`  
**Date:** 2026-09-26

---

## PART 1: API ENDPOINT COVERAGE MATRIX

| Feature | Backend Endpoint | Method | PWA Currently Uses | Status | Action |
|---------|-----------------|--------|-------------------|--------|--------|
| Incident creation | `/api/v1/incidents` | POST | Mock (Zustand) | ❌ NOT WIRED | Wire client.ts |
| Incident list | `/api/v1/incidents` | GET | Mock (Zustand) | ❌ NOT WIRED | Wire client.ts |
| Incident detail | `/api/v1/incidents/{id}` | GET | Mock (Zustand) | ❌ NOT WIRED | Wire client.ts |
| Understanding | `/api/v1/incidents/{id}/understand` | POST | Mock (Zustand) | ❌ NOT WIRED | Wire client.ts |
| Context | `/api/v1/incidents/{id}/context` | POST | Mock (Zustand) | ❌ NOT WIRED | Wire client.ts |
| Decision | `/api/v1/incidents/{id}/decision` | POST/GET | Mock (Zustand) | ❌ NOT WIRED | Wire client.ts |
| Policy | `/api/v1/incidents/{id}/policy-evaluation` | POST/GET | Mock (Zustand) | ❌ NOT WIRED | Wire client.ts |
| Task list | `/api/v1/tasks?incident_id={id}` | GET | Mock (Zustand) | ❌ NOT WIRED | Wire client.ts |
| Task detail | `/api/v1/tasks/{id}` | GET | Mock (Zustand) | ❌ NOT WIRED | Wire client.ts |
| Task create | `/api/v1/tasks` | POST | Not implemented | ❌ NOT WIRED | Wire client.ts |
| Task approve | `/api/v1/tasks/{id}/approve` | POST | Not implemented | ❌ NOT WIRED | Wire client.ts |
| Task assign | `/api/v1/tasks/{id}/assign` | POST | Not implemented | ❌ NOT WIRED | Wire client.ts |
| Task start | `/api/v1/tasks/{id}/start` | POST | Mock (Zustand) | ❌ NOT WIRED | Wire client.ts |
| Task complete | `/api/v1/tasks/{id}/complete` | POST | Mock (Zustand) | ❌ NOT WIRED | Wire client.ts |
| Evidence submit | `/api/v1/tasks/{id}/evidence` | POST | Mock (Zustand) | ❌ NOT WIRED | Wire client.ts |
| Evidence list | `/api/v1/tasks/{id}/evidence` | GET | Mock (Zustand) | ❌ NOT WIRED | Wire client.ts |
| Verification | `/api/v1/tasks/{id}/verify` | POST | Mock (Zustand) | ❌ NOT WIRED | Wire client.ts |
| Incident outcome | `/api/v1/incidents/{id}/outcome` | GET | Mock (Zustand) | ❌ NOT WIRED | Wire client.ts |
| Task outcome | `/api/v1/tasks/{id}/outcome` | GET | Not implemented | ❌ NOT WIRED | Wire client.ts |
| Replay | `/api/v1/incidents/{id}/replay` | GET | `incident.events` (mock) | ❌ NOT WIRED | Wire client.ts |
| Metrics | `/api/v1/metrics/operations` | GET | Frontend-calculated | ❌ ARCHITECTURE VIOLATION | Wire + remove calc |
| Analytics overview | `/api/v1/analytics/overview` | GET | `OpsApiClient.getAnalyticsOverview` | ❌ ENDPOINT MISSING | Remove or add backend |
| Demo reset | `/api/v1/demo/reset` | POST | Not in PWA | ⚠️ CLI only | Optional PWA button |
| Health | `/api/v1/health` | GET | Not in PWA | ✅ N/A | |

---

## PART 2: DATA MODEL CONTRACT MATRIX

### 2.1 Incident

| Field | Frontend (models.ts) | Backend (OpenAPI) | Status |
|-------|---------------------|-------------------|--------|
| `id` | `string` ("OP-2048") | `string` ("OP-XXXXXX") | ✅ Compatible |
| `status` | `IncidentStatus` (14 values) | Backend enum | ⚠️ Verify alignment |
| `priority` | `"P1"\|"P2"\|"P3"\|"P4"` | Backend priority | ✅ Likely compatible |
| `reporterId` | `string` | `reporter_name: string` | ⚠️ camelCase vs snake_case |
| `originalSignal` | `string` | `signal: string` | ⚠️ Field name mismatch |
| `extractedSignal` | `ExtractedSignal` object | Nested in understanding | C: Needs mapping |
| `context` | `OperationalContext` | Separate endpoint | C: Needs separate fetch |
| `decision` | `Decision` | Separate endpoint | C: Needs separate fetch |
| `events` | `IncidentEvent[]` | `/replay` endpoint | C: Different shape |
| `taskId` | `string?` | Task linkage | Needs verification |

### 2.2 Task

| Field | Frontend (models.ts) | Backend | Status |
|-------|---------------------|---------|--------|
| `id` | `string` | `string` | ✅ |
| `status` | `"Unassigned"\|"In Progress"` | `PENDING\|IN_PROGRESS` | ❌ Case mismatch |
| `evidence` | `Evidence[]` | Separate endpoint | C: Needs separate fetch |
| `assigneeId` | `string?` | `assigned_to?: string` | ⚠️ Naming |

### 2.3 Evidence

| Field | Frontend | Backend | Status |
|-------|----------|---------|--------|
| `type` | `"Photo"\|"Video"\|"Note"\|"Voice"` | Backend enum | ⚠️ Verify alignment |
| `url` | `string?` | May not exist | Needs check |
| `text` | `string?` | `notes?: string` | ⚠️ Naming |

### 2.4 Outcome

| Field | Frontend | Backend | Status |
|-------|----------|---------|--------|
| `type` | `"RESOLVED"\|"PARTIALLY_RESOLVED"\|"NOT_RESOLVED"` | Same | ✅ |
| `verifiedBy` | `string` | `verified_by: string` | ⚠️ camelCase |

---

## PART 3: REQUEST BODY MISMATCHES

### POST /api/v1/incidents

| | Frontend sends | Backend expects | Fix |
|-|---------------|-----------------|-----|
| Signal field | `signal` | `signal` | ✅ |
| Reporter | `reporterName` (camelCase) | `reporter_name` (snake_case) | Frontend: use snake_case in fetch body |

### POST /api/v1/incidents/{id}/verify (Frontend client.ts)

| | Frontend sends | Backend expects | Fix |
|-|---------------|-----------------|-----|
| Body | `{result, reason}` | Check OpenAPI | Verify field names |
| URL | `/incidents/{id}/verify` | `/tasks/{id}/verify` | ❌ URL mismatch — verify is on Task not Incident |

---

## PART 4: STATUS ENUM ALIGNMENT

### IncidentStatus — Frontend vs Backend

Frontend declares:
```
NEW | UNDERSTANDING | CONTEXTUALIZED | DECISION_PENDING | AWAITING_APPROVAL |
ASSIGNED | IN_PROGRESS | AWAITING_VERIFICATION | RESOLVED | CLOSED |
BLOCKED | REASSIGNED | REWORK_REQUIRED | ESCALATED
```

Backend states (from domain model):
```
NEW | UNDERSTANDING | CONTEXTUALIZED | DECISION_PENDING | AWAITING_APPROVAL |
ASSIGNED | IN_PROGRESS | AWAITING_VERIFICATION | RESOLVED | CLOSED
```

**Gap:** Frontend has `BLOCKED`, `REASSIGNED`, `REWORK_REQUIRED`, `ESCALATED` which may not exist in backend enum.  
**Action:** Verify backend. If missing, frontend type is forward-declaring (harmless for demo).

### TaskStatus — Frontend vs Backend

Frontend: `"Unassigned" | "Assigned" | "Accepted" | "In Progress" | "Completed" | "Blocked"` (Pascal/space case)  
Backend: `PENDING | ASSIGNED | ACCEPTED | IN_PROGRESS | COMPLETED` (SCREAMING_SNAKE)

**Action:** Add display mapper in frontend. Do NOT change backend.

---

## PART 5: ENVIRONMENT & CONFIGURATION

| Variable | Required By | Set Where | Current State |
|----------|------------|-----------|---------------|
| `NEXT_PUBLIC_API_URL` | PWA | `apps/web/.env.local` | ❌ NOT SET (falls back to "mock") |
| `DATABASE_URL` | Rust API | `services/api/.env` | ✅ Configured |
| `GEMINI_API_KEY` (or 1-10) | Rust API | `services/api/.env` | ✅ Configured |
| `LAYA_BASE_URL` | Rust API | `services/api/.env` | ✅ Configured |
| `RUST_LOG` | Rust API | Shell/env | ✅ Works |
| `CORS_ORIGINS` | Rust API | `.env` or config | ⚠️ Needs localhost:3000 |

---

## PART 6: CORS CONFIGURATION

- Backend currently configured with CORS — need to verify `localhost:3000` is allowed
- Frontend runs on `localhost:3000` (Next.js default)
- Backend runs on `localhost:3001` (or configured port)

**Action:** Audit `services/api/src/http/mod.rs` CORS config.

---

## PART 7: SECURITY AUDIT

| Check | Status |
|-------|--------|
| No Gemini keys in `apps/web` | ✅ Confirmed — no secrets in PWA |
| No Laya keys in `apps/web` | ✅ Confirmed |
| No DB connection strings in `apps/web` | ✅ Confirmed |
| No direct AI calls from PWA | ✅ Confirmed |
| No direct DB access from PWA | ✅ Confirmed |
| `NEXT_PUBLIC_*` env only in PWA | ✅ Confirmed |

---

## PART 8: MISSING BACKEND ENDPOINT

`GET /api/v1/analytics/overview` — called by `OpsApiClient.getAnalyticsOverview` in `client.ts`  
**Reality:** No such endpoint exists. Analytics page currently uses frontend-calculated metrics.  
**Decision:** Remove `getAnalyticsOverview` from client.ts. Wire analytics page to `GET /api/v1/metrics/operations`.
