# OPSPILOT — JOINT INTEGRATION PLAN
# Founder A (Rust Backend/CLI) + Founder B (Next.js PWA)

**Date:** 2026-09-26  
**Status:** IN PROGRESS  
**Git Sync:** `52d297f` (Founder B) fast-forwarded onto `5b02759` (Founder A). No conflicts.

---

## 1. ARCHITECTURE CONFIRMATION

```
                    OPSPILOT
                       |
           +-----------+-----------+
           |                       |
       NEXT.JS PWA             RUST CLI
     (apps/web)              (tools/cli)
           |                       |
           +-----------+-----------+
                       |
                       v
              RUST OPSPILOT CORE
              (services/api — Axum + SQLite)
                       |
          +------------+------------+
          |            |            |
       SQLite        Gemini       Laya
          |                         |
          +-----+-------------------+
                |
           OKF / Context Engine
                |
          Policy Engine
                |
         Workflow Engine
                |
           Execution
                |
         Verification
                |
            Outcome
                |
         Memory / Replay
```

ONE backend. TWO interfaces. ONE shared operational state.

---

## 2. INTEGRATION PHASES

### Phase 1: Pre-Integration Audit ✅
- Git state inspected before any destructive operation
- Founder B changes reviewed before pull
- Only untracked `opspilot.db` on Founder A machine — safe
- Fast-forward merge executed: no conflicts

### Phase 2: Build Verification ✅
- Rust backend: 28/28 tests passing
- Next.js PWA: clean build, 0 errors
- npm: 0 vulnerabilities

### Phase 3: Contract Audit (IN PROGRESS)
- Map every PWA API assumption against `packages/contracts/openapi/openapi.yaml`
- Identify mock/stub gaps that need real API wiring

### Phase 4: Integration Defect Resolution
- Fix contract mismatches at smallest responsible layer
- Wire PWA to real backend endpoints where gaps exist
- Add CORS, env var, and API client configuration

### Phase 5: End-to-End Integration Test
- `opspilot demo reset` → PWA incident list → full lifecycle via both interfaces

### Phase 6: Final Documentation + Freeze

---

## 3. CRITICAL FINDINGS FROM FOUNDER B AUDIT

### 3.1 Current PWA Data Layer
- **ALL pages use `useOpsStore` (Zustand)** — this is a mock-only Zustand store
- **Zero live API calls** to Rust backend from any page
- `apps/web/src/domain/api/client.ts` exists but is not used by any component
- All state mutations happen inside the Zustand store (frontend-local)

### 3.2 What This Means
| Concern | Impact |
|---------|--------|
| Incident creation via PWA → Zustand only | Does not reach Rust backend |
| Incident list → from mock store only | Does not fetch `GET /api/v1/incidents` |
| Replay page → reads `incident.events` from mock store | Does not call `GET /api/v1/incidents/{id}/replay` |
| Analytics → calculates metrics from mock incidents | Does not call `GET /api/v1/metrics/operations` |
| Task actions → mock state transitions | Does not call any task endpoint |
| Verification → mock only | Does not call verification endpoint |

### 3.3 What Founder B Has Correctly Built
- ✅ Full UI routing structure (`/app/incidents`, `/app/incidents/[id]`, `/app/tasks`, etc.)
- ✅ All page components with correct visual hierarchy
- ✅ Design system (badge, button, card, input, textarea)
- ✅ Layout (sidebar, topbar)
- ✅ `PROPOSED_SHARED_CONTRACT.md` — accurate documentation of what the real API should return
- ✅ `api/client.ts` stub with correct URL shapes for critical endpoints
- ✅ PWA manifest for mobile installation
- ✅ TypeScript types in `models.ts` that broadly match backend schemas

### 3.4 Contract Mismatches Found

| Frontend Assumption | Backend Reality | Classification |
|---------------------|-----------------|---------------|
| `POST /api/v1/incidents` body: `{signal, reporterName}` | Backend expects `{signal, reporter_name}` (snake_case) | C: Contract mismatch |
| Incident ID format: `"OP-2048"` | Backend ID format: `"OP-XXXXXX"` (6 digits) | ✅ Compatible |
| `IncidentStatus` includes `"ESCALATED"`, `"REASSIGNED"` | Backend status enum may differ | Needs verification |
| `GET /api/v1/analytics/overview` called | No such endpoint in backend | C: Missing endpoint |
| Replay reads from `incident.events` | Backend: `GET /api/v1/incidents/{id}/replay` returns `ReplayResponse` | C: Needs wiring |
| Task status: `"Unassigned" | "Assigned" | "In Progress"` (Pascal) | Backend: `PENDING | ASSIGNED | IN_PROGRESS` (SCREAMING_SNAKE) | C: Case mismatch |
| Metrics computed frontend-side | Backend: `GET /api/v1/metrics/operations` is authoritative | C: Architecture violation |
| Auth: none (hardcoded "Aisha Khan") | Backend: actor/authority model (Student/Technician/Supervisor) | D: Demo config |

---

## 4. INTEGRATION ACTIONS REQUIRED

### P0 — Critical (must fix for integration)
1. **CORS**: Verify Rust backend allows `localhost:3000` (PWA dev origin)
2. **Environment**: Create `apps/web/.env.local` with `NEXT_PUBLIC_API_URL`
3. **API Client**: Wire incident list and incident detail to real backend
4. **Request format**: Fix snake_case/camelCase mismatches in API client

### P1 — Important (needed for demo correctness)
5. **Replay page**: Wire to `GET /api/v1/incidents/{id}/replay`
6. **Metrics/Analytics**: Wire to `GET /api/v1/metrics/operations` (remove frontend calculation)
7. **Task status normalization**: Map backend SCREAMING_SNAKE to frontend display strings
8. **Demo reset button**: PWA should call `POST /api/v1/demo/reset` (or use CLI)

### P2 — Demo Quality
9. **Loading states**: Add while API calls are in flight
10. **Error states**: Display useful messages for 4xx/5xx
11. **Polling**: Auto-refresh incident status while AI processing (understanding/context/decision)

---

## 5. ARCHITECTURE BOUNDARY RULES (MUST NOT VIOLATE)
- PWA NEVER accesses SQLite or PostgreSQL directly
- PWA NEVER contains Gemini API keys
- PWA NEVER contains Laya API keys  
- PWA NEVER calculates authorization decisions locally
- Backend remains authoritative for all state
- Frontend renders backend truth

---

## 6. DEFINITION OF DONE
See `integration-status.md` for checklist tracking.
