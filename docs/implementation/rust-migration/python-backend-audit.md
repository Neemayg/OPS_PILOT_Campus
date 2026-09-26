# Python Backend Audit — Slices A through D

## 1. Overview & Architecture

The initial prototype implementation of the OpsPilot API backend was built using Python (FastAPI 0.115+, Pydantic v2, SQLAlchemy 2.0 async, Alembic) inside `services/api/`. It provided asynchronous REST endpoints for Incident creation, Gemini understanding, OKF operational context assembly, and Laya decision generation.

---

## 2. API Endpoints Audited

| Endpoint | Method | Slice | Functionality | Status in Python | Rust Target Route |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `/health` | GET | Stage 0 | System health check | Operational | `/health` |
| `/api/v1/incidents` | POST | Slice A | Create new raw incident (status: `reported`) | Operational | `/api/v1/incidents` |
| `/api/v1/incidents` | GET | Slice A | List incidents (paginated/filtered) | Operational | `/api/v1/incidents` |
| `/api/v1/incidents/{id}` | GET | Slice A | Get incident by ID | Operational | `/api/v1/incidents/{id}` |
| `/api/v1/incidents/{id}/understand` | POST | Slice B | Trigger Gemini AI incident understanding | Operational | `/api/v1/incidents/{id}/understand` |
| `/api/v1/incidents/{id}/understand` | GET | Slice B | Get latest Gemini understanding | Operational | `/api/v1/incidents/{id}/understand` |
| `/api/v1/incidents/{id}/context` | POST | Slice C | Synthesize OKF operational context bundle | Operational | `/api/v1/incidents/{id}/context` |
| `/api/v1/incidents/{id}/context` | GET | Slice C | Get latest operational context bundle | Operational | `/api/v1/incidents/{id}/context` |
| `/api/v1/incidents/{id}/decision` | POST | Slice D | Generate Laya typed decision recommendation | Operational | `/api/v1/incidents/{id}/decision` |
| `/api/v1/incidents/{id}/decision` | GET | Slice D | Get latest Laya decision recommendation | Operational | `/api/v1/incidents/{id}/decision` |

---

## 3. Database Models & Schema Audit

1. **`incidents`**: Canonical incident storage. Key columns: `id` (PK, string), `raw_signal` (Text), `reporter_id` (String), `location_id` (String), `asset_id` (String), `status` (String, default `reported`), `created_at` (DateTime TZ), `updated_at` (DateTime TZ).
2. **`audit_events`**: Immutable audit ledger. Key columns: `id` (PK), `event_type` (String), `resource_type` (String), `resource_id` (String), `actor_id` (String), `timestamp` (DateTime TZ), `details` (JSON/JSONB).
3. **`incident_understandings`**: Gemini AI understanding result storage. Key columns: `id` (PK), `incident_id` (FK), `model_provider`, `model_version`, `project_id`, `prompt_version`, `summary`, `language`, `category_candidate`, `issue_candidate`, `location_candidate` (JSON), `asset_candidate` (JSON), `structured_payload` (JSON), `confidence` (Float), `created_at` (DateTime TZ).
4. **`incident_contexts`**: OKF Context engine bundle persistence. Key columns: `id` (PK), `incident_id` (FK), `context_version`, `knowledge_version`, `resolved_entities` (JSON), `relationships` (JSON), `relevant_facts` (JSON), `procedures` (JSON), `policies` (JSON), `people` (JSON), `assets` (JSON), `history` (JSON), `evidence` (JSON), `uncertainties` (JSON), `structured_payload` (JSON), `created_at` (DateTime TZ).
5. **`incident_decisions`**: Laya decision engine recommendation storage. Key columns: `id` (PK), `incident_id` (FK), `context_id` (FK), `model_provider`, `model_version`, `preset_version`, `recommended_priority` (String), `recommended_routing` (String), `requires_approval` (Boolean), `escalation_level` (String), `confidence` (Float), `reasoning` (Text), `structured_payload` (JSON), `created_at` (DateTime TZ).

---

## 4. Operational Business Logic Audited

- **Slice A**: Enforces server-side ID creation (`OP-XXXXXX`), sets initial status to `reported` regardless of user payload, emits atomic `INCIDENT_CREATED` audit event.
- **Slice B**: Calls Gemini API using `GeminiCapacityPool` (round-robin project key rotation), parses JSON schema output into structured understanding model, emits `INCIDENT_UNDERSTOOD` audit event.
- **Slice C**: Parses OKF v1 JSON knowledge objects from `knowledge/okf/`, executes `EntityResolver` (exact token match, aliases, location-constrained asset lookup), traverses graph relationships and procedural SOPs, emits `CONTEXT_ASSEMBLED` audit event.
- **Slice D**: Assembles `DecisionInputBuilder` payload, routes to Laya service HTTP endpoint (`http://localhost:8001/api/v1/decision` or fallback evaluator), validates typed primitives (`score`, `choice`, `noul`), checks prerequisites (returns 422 if understanding or context missing), emits `DECISION_GENERATED` audit event.

---

## 5. Migration Component Mapping Table

| Python Component | Current Responsibility | Rust Destination | Migration Status |
| :--- | :--- | :--- | :--- |
| `app/main.py` | FastAPI application setup & middleware | `src/main.rs` & `src/http/server.rs` | Pending Port |
| `app/core/config.py` | Environment variable settings | `src/config/mod.rs` | Pending Port |
| `app/db/session.py` | SQLAlchemy Async engine & sessions | `src/db/mod.rs` (SQLx connection pool) | Pending Port |
| `app/models/*` | SQLAlchemy ORM Models | `src/domain/*` & `src/db/models/*` | Pending Port |
| `app/schemas/*` | Pydantic Request/Response DTOs | `src/http/schemas/*` (Serde structs) | Pending Port |
| `app/services/incident.py` | Incident CRUD & domain logic | `src/application/incident_service.rs` | Pending Port |
| `app/ai/gemini.py` | Gemini client & capacity pool | `src/ai/gemini.rs` | Pending Port |
| `app/knowledge/*` | OKF Registry, Resolver, Context Builder | `src/knowledge/*` | Pending Port |
| `app/ai/laya_client.py` | Laya Decision service HTTP client | `src/ai/laya.rs` | Pending Port |
