# OpsPilot PWA Current State & System Audit

## 1. System Architecture Overview

OpsPilot uses a **single authoritative backend model**:

```text
[ Next.js PWA ]  ──┐
                   ├──> [ Unified API Client (client.ts) ] ──> [ Rust Core Backend (Axum) ] ──> [ SQLite DB ]
[ Rust CLI ]     ──┘
```

- **Backend Service**: Rust Axum HTTP service listening on `0.0.0.0:8000` (or `$PORT` on cloud containers). SQLite storage initialized via SQLx with schema migrations.
- **Frontend PWA**: Next.js 16 (App Router), Tailwind CSS, React, TypeScript (`apps/web`).
- **CLI**: Rust CLI (`services/api` / `crates`) interacting directly with the backend API endpoints.
- **API client**: [`apps/web/src/domain/api/client.ts`](file:///Users/neemaysmac/Desktop/_OPS_PILOT/apps/web/src/domain/api/client.ts) acting as the single network boundary between Next.js and the Rust backend.

---

## 2. Environment & Network Configuration

- **Backend Base URL**: `process.env.NEXT_PUBLIC_API_URL || "http://localhost:8000"`
- **CLI Base URL**: Defaults to `http://localhost:8000`
- **Database**: SQLite at `DATABASE_URL` (defaults to `sqlite:///tmp/opspilot.db?mode=rwc` in production, or in-memory fallback).

---

## 3. Fallback Engine Policy

To preserve architectural honesty:
- **Live Backend Mode**: When `NEXT_PUBLIC_API_URL` is reachable, the PWA displays 100% authoritative state from the Rust backend.
- **Fallback / Demo Mode**: If network fetch fails, `client.ts` uses local seed fixtures for demonstration, but the UI explicitly indicates fallback mode via a status banner so users are never misled.

---

## 4. Current Audit Matrix

| Module | Route / File | Data Source | Status |
| :--- | :--- | :--- | :--- |
| **Overview Dashboard** | `/app/page.tsx` | `MetricsApi`, `IncidentApi` | Real Backend Data (KPI metrics + incidents) |
| **Incidents Feed** | `/app/incidents/page.tsx` | `IncidentApi` | Real Backend Data |
| **Incident Report** | `/app/incidents/report/page.tsx` | `IncidentApi.create` | Real Backend Persistence |
| **Incident Detail** | `/app/incidents/[id]/page.tsx` | `IncidentApi.get` | Real Backend Data |
| **AI Understanding** | `/app/incidents/[id]/understanding` | `UnderstandingApi` | Real Backend Gemini Parsing |
| **OKF Context** | `/app/incidents/[id]/context` | `ContextApi` | Real Backend Graph Context |
| **Laya Decision** | `/app/incidents/[id]/decision` | `DecisionApi` | Real Backend Policy Engine |
| **Task Verification** | `/app/incidents/[id]/verification` | `VerificationApi` | Real Backend Governance |
| **Audit Replay** | `/app/incidents/[id]/replay` | `ReplayApi` | Real Backend Audit Logs |
| **Task Management** | `/app/tasks/page.tsx` | `TaskApi` | Real Backend Tasks |
| **Technician View** | `/app/technician/page.tsx` | `TaskApi` | Real Backend Technician Tasks |
| **Operational Graph** | `/app/graph/page.tsx` | `IncidentApi`, `ContextApi`, `OutcomeApi` | Real Backend Entities |
| **Analytics Dashboard**| `/app/analytics/page.tsx` | `MetricsApi` | Real Backend Operations Metrics |
