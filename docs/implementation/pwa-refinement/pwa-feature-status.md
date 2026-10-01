# OpsPilot PWA Feature Status Matrix

| Module / Route | Status | Authoritative Backend Path | Verification Method |
| :--- | :--- | :--- | :--- |
| **Overview Dashboard** (`/app`) | Implemented | `MetricsApi.getOperations()`, `IncidentApi.list()` | Validated live data rendering & metrics display |
| **Incident List** (`/app/incidents`) | Implemented | `IncidentApi.list()` | Filter by status/priority, refresh, navigation |
| **Incident Report** (`/app/incidents/report`) | Implemented | `IncidentApi.create()` | Submit signal with voice/photo metadata |
| **Incident Detail** (`/app/incidents/[id]`) | Implemented | `IncidentApi.get()`, `UnderstandingApi.get()`, `ContextApi.get()`, `DecisionApi.get()`, `PolicyApi.get()` | Full AI pipeline execution & stage transitions |
| **AI Understanding** (`/app/incidents/[id]/understanding`) | Implemented | `UnderstandingApi.trigger()` | Gemini extraction review |
| **OKF Context** (`/app/incidents/[id]/context`) | Implemented | `ContextApi.trigger()` | Entity context resolution |
| **Laya Decision** (`/app/incidents/[id]/decision`) | Implemented | `DecisionApi.trigger()`, `PolicyApi.trigger()` | Laya decision engine & policy validation |
| **Audit Replay** (`/app/incidents/[id]/replay`) | Implemented | `ReplayApi.get()` | Event audit log timeline |
| **Task Management** (`/app/tasks`) | Implemented | `TaskApi.list()`, `TaskApi.get()` | Real task list & task detail view |
| **Technician Work Queue** (`/app/technician`) | Implemented | `TaskApi.list({ assigned_to: "tech-hvac-01" })` | Mobile technician queue & task actions |
| **Task Verification** (`/app/incidents/[id]/verification`) | Implemented | `VerificationApi.get()`, `VerificationApi.verify()` | Supervisor verification sign-off |
| **Operational Graph** (`/app/graph`) | Implemented | `IncidentApi`, `ContextApi`, `OutcomeApi` | Dynamic SVG entity node & relationship rendering |
| **Operations Analytics** (`/app/analytics`) | Implemented | `MetricsApi.getOperations()` | Operations MTTA, MTTR, SLA compliance graphs |
