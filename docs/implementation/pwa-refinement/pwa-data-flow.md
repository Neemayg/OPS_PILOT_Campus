# OpsPilot PWA Data Flow Specification

## 1. Unified Data Flow Pipeline

```text
[ User Action in Next.js Page ]
               │
               ▼
   [ Domain API Client (client.ts) ]
               │
               ▼  HTTP REST Request (x-actor-id, x-actor-authority)
   [ Axum Router in Rust Core Backend ]
               │
               ├──> [ SQLite Database (sqlx) ]
               ├──> [ Gemini AI Engine ]
               ├──> [ Laya Decision Engine ]
               └──> [ OKF Knowledge Base ]
               │
               ▼  Authoritative Response JSON
   [ Domain API Client Normalization ]
               │
               ▼
   [ React State Update & Re-render ]
```

## 2. Shared PWA & CLI API Contracts

All endpoints in `apps/web/src/domain/api/client.ts` hit the same Rust Axum HTTP handlers:

| Capability | PWA Client Method | Backend Route | CLI Command Equivalent |
| :--- | :--- | :--- | :--- |
| **List Incidents** | `IncidentApi.list()` | `GET /api/v1/incidents` | `opspilot incident list` |
| **Get Incident** | `IncidentApi.get(id)` | `GET /api/v1/incidents/:id` | `opspilot incident get <id>` |
| **Create Incident** | `IncidentApi.create(signal, reporter)` | `POST /api/v1/incidents` | `opspilot incident report "<signal>"` |
| **AI Understanding** | `UnderstandingApi.trigger(id)` | `POST /api/v1/incidents/:id/understand` | `opspilot incident understand <id>` |
| **Assemble Context** | `ContextApi.trigger(id)` | `POST /api/v1/incidents/:id/context` | `opspilot incident context <id>` |
| **Run Decision** | `DecisionApi.trigger(id)` | `POST /api/v1/incidents/:id/decision` | `opspilot incident decide <id>` |
| **Evaluate Policy** | `PolicyApi.trigger(id)` | `POST /api/v1/incidents/:id/policy-evaluation` | `opspilot incident evaluate <id>` |
| **List Tasks** | `TaskApi.list(params)` | `GET /api/v1/tasks` | `opspilot task list` |
| **Start Task** | `TaskApi.start(id, actor)` | `POST /api/v1/tasks/:id/start` | `opspilot task start <id>` |
| **Complete Task** | `TaskApi.complete(id, actor)` | `POST /api/v1/tasks/:id/complete` | `opspilot task complete <id>` |
| **Submit Evidence** | `EvidenceApi.submit(...)` | `POST /api/v1/tasks/:id/evidence` | `opspilot task evidence <id>` |
| **Verify Task** | `VerificationApi.verify(...)` | `POST /api/v1/tasks/:id/verify` | `opspilot task verify <id>` |
| **Audit Replay** | `ReplayApi.get(id)` | `GET /api/v1/incidents/:id/replay` | `opspilot replay <id>` |
| **Metrics** | `MetricsApi.getOperations()` | `GET /api/v1/metrics/operations` | `opspilot metrics` |
| **Demo Reset** | `DemoApi.reset()` | `POST /api/v1/demo/reset` | `opspilot demo reset` |
