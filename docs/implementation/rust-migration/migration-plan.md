# OpsPilot Rust Core Migration Plan

## Objectives
Migrate the OpsPilot operational core from Python (FastAPI) to Rust (Axum + SQLx) for Slices A through D with 100% API contract and behavioral parity.

## Migration Steps
1. **Audit & Architecture Ratification**: Produce Python Audit (`python-backend-audit.md`), Rust Architecture (`rust-core-architecture.md`), and ADR (`ADR-0002`).
2. **Setup Rust Crate in `services/api/`**: Move Python codebase to `services/api_python_reference/`. Initialize Cargo package in `services/api/` with Axum, Tokio, SQLx, Serde, Reqwest.
3. **Port Slice A (Incident Core)**:
   - Database schema & SQLx migration for `incidents` and `audit_events`.
   - `POST /api/v1/incidents` (with server-assigned ID `OP-XXXXXX`, status `reported`, and `INCIDENT_CREATED` audit event).
   - `GET /api/v1/incidents` & `GET /api/v1/incidents/{id}`.
   - `GET /health`.
4. **Port Slice B (Gemini Incident Understanding)**:
   - Gemini API HTTP client & `GeminiCapacityPool`.
   - `POST /api/v1/incidents/{id}/understand` & `GET /api/v1/incidents/{id}/understand`.
   - `INCIDENT_UNDERSTOOD` audit logging.
5. **Port Slice C (Operational Context Engine)**:
   - OKF file loader, `KnowledgeRegistry`, `EntityResolver` (exact/alias/location-constrained matching), `ContextBuilder`.
   - `POST /api/v1/incidents/{id}/context` & `GET /api/v1/incidents/{id}/context`.
   - `CONTEXT_ASSEMBLED` audit logging.
6. **Port Slice D (Laya Operational Decision Engine)**:
   - `DecisionInputBuilder` JSON state construction.
   - Laya HTTP service integration (`http://localhost:8001/api/v1/decision` + fallback).
   - `POST /api/v1/incidents/{id}/decision` & `GET /api/v1/incidents/{id}/decision`.
   - Prerequisites enforcement (422 response if missing understanding/context).
   - `DECISION_GENERATED` audit logging.
7. **Testing & Parity Verification**:
   - Rust integration & unit tests (`cargo test`).
   - CLI target update (`tools/cli`).
   - Test script validation (`scripts/dev/test-all.sh`).
