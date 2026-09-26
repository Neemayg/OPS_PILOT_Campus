# OpsPilot — Current Implementation State

## Active Slice & Status

- **Current Architectural State**: **RUST CORE MIGRATION GATE COMPLETE**
- **Authoritative Backend**: **RUST CORE (`services/api`)**
- **Python Backend Disposition**: Deprecated & preserved for reference only (`services/api_python_reference`)
- **Slice A (Incident Core)**: **COMPLETE (Rust Core)**
- **Slice B (Gemini Incident Understanding)**: **COMPLETE (Rust Core)**
- **Slice C (Operational Context Engine)**: **COMPLETE (Rust Core)**
- **Slice D (Laya Operational Decision Engine)**: **COMPLETE (Rust Core)**
- **Next Slice**: **SLICE E — DETERMINISTIC POLICY ENGINE**

---

## Implemented Components & Boundaries

### Rust Core API (`services/api`)
- `GET /health`: System health check (`status`, `service`, `backend`, `version`).
- `POST /api/v1/incidents`: Creates incident in canonical `reported` state.
- `GET /api/v1/incidents/{id}`: Fetches incident by ID.
- `GET /api/v1/incidents`: Lists paginated incidents.
- `POST /api/v1/incidents/{id}/understand`: Invokes Gemini capacity pool to extract structured understanding.
- `GET /api/v1/incidents/{id}/understand`: Fetches latest understanding.
- `POST /api/v1/incidents/{id}/context`: Assembles OKF operational context bundle.
- `GET /api/v1/incidents/{id}/context`: Fetches latest context bundle.
- `POST /api/v1/incidents/{id}/decision`: Evaluates Laya typed operational decisions (Priority: score, Routing: choice, Approval: noul, Escalation: choice), stores result in `incident_decisions`, and records `DECISION_GENERATED` audit event. Enforces prerequisite check (422 response if missing understanding/context).
- `GET /api/v1/incidents/{id}/decision`: Fetches latest stored decision recommendation.

### Laya Decision Engine Service Boundary (`services/laya`)
- `POST /api/v1/decision`: Dedicated Python microservice on port 8001 evaluating typed decision primitives.

### Rust CLI (`tools/cli`)
- Targets Rust Core HTTP API directly.

---

## Verification & Test Execution Status

- **Rust Core API Test Suite (`services/api`)**: All integration tests passed cleanly (`cargo test`).
- **Laya Microservice Test Suite (`services/laya`)**: All unit & API tests passed cleanly (`pytest`).
- **OKF Validation**: All OKF documents verified valid.
