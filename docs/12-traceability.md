# OpsPilot — Requirements Traceability Matrix

## Slice A, B, C & D Traceability Matrix (Rust Core Backend)

| Requirement | API Endpoint | Domain Service / Module | Database Model / Component | Automated Test | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **REQ-CORE-01**: Rust Core Authoritative Monolith | `GET /health` | `src/main.rs` & `src/http/` | Tokio + Axum + SQLx (`services/api`) | `test_health_check` | **VERIFIED** |
| **REQ-INC-01**: Natural language signal submission | `POST /api/v1/incidents` | `http/handlers/incidents.rs` | `incidents` table (`raw_signal`) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-INC-02**: Initial state enforcement (`reported`) | `POST /api/v1/incidents` | `http/handlers/incidents.rs` | `incidents` table (`status`) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-INC-03**: Atomic incident creation audit logging | `POST /api/v1/incidents` | `audit/mod.rs` | `audit_events` table (`INCIDENT_CREATED`) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-INC-04**: Incident retrieval by unique ID | `GET /api/v1/incidents/{id}` | `http/handlers/incidents.rs` | `incidents` table (`id`) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-INC-05**: Paginated incident collection list | `GET /api/v1/incidents` | `http/handlers/incidents.rs` | `incidents` table (`created_at DESC`) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-AI-01**: Gemini Multilingual Signal Understanding | `POST /api/v1/incidents/{id}/understand` | `ai/gemini.rs` | `GeminiCapacityPool` | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-AI-02**: Configurable Gemini Model Identifier | `POST /api/v1/incidents/{id}/understand` | `config.rs` | `config.gemini_model` (`gemini-2.0-flash`) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-AI-03**: Persisted AI Understanding Storage | `POST /api/v1/incidents/{id}/understand` | `http/handlers/understanding.rs` | `incident_understandings` table | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-AI-04**: Atomic Understanding Audit Trail | `POST /api/v1/incidents/{id}/understand` | `audit/mod.rs` | `audit_events` table (`INCIDENT_UNDERSTOOD`) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-CTX-01**: OKF v1 Knowledge Base Registry & Validation | N/A | `knowledge/okf.rs` | `knowledge/okf/` | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-CTX-02**: Deterministic Entity Resolution | N/A | `knowledge/resolver.rs` | Alias index & Location Constraints | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-CTX-03**: Evidence-Backed Operational Context Assembly | `POST /api/v1/incidents/{id}/context` | `knowledge/context_builder.rs` | `ContextBuilder.build_context_bundle` | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-CTX-04**: Persisted Context Bundle Storage | `POST /api/v1/incidents/{id}/context` | `http/handlers/context.rs` | `incident_contexts` table | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-CTX-05**: Atomic Context Assembly Audit Trail | `POST /api/v1/incidents/{id}/context` | `audit/mod.rs` | `audit_events` table (`CONTEXT_ASSEMBLED`) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-DEC-01**: Laya Decision Input State Builder | N/A | `http/handlers/decision.rs` | `LayaClient` / `services/laya` | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-DEC-02**: Typed Operational Decision Primitives (score, choice, noul) | `POST /api/v1/incidents/{id}/decision` | `ai/laya.rs` | `RecommendationPayload` | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-DEC-03**: Persisted Decision Recommendation Storage | `POST /api/v1/incidents/{id}/decision` | `http/handlers/decision.rs` | `incident_decisions` table | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-DEC-04**: Prerequisite Enforcement & Missing Context Check | `POST /api/v1/incidents/{id}/decision` | `http/handlers/decision.rs` | Prerequisite Validation (422 Error) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |
| **REQ-DEC-05**: Atomic Decision Generation Audit Trail | `POST /api/v1/incidents/{id}/decision` | `audit/mod.rs` | `audit_events` table (`DECISION_GENERATED`) | `test_slice_a_b_c_d_full_flow` | **VERIFIED** |

---

> **Note**: Implementation completion is verified against internal software automated tests. Customer/field validation occurs separately during CampusOps trial runs.
