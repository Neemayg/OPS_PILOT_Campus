# OpsPilot — Requirements Traceability Matrix

## Slice A, B, C & D Traceability Matrix

| Requirement | API Endpoint | Domain Service / Module | Database Model / Component | Automated Test | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **REQ-INC-01**: Natural language signal submission | `POST /api/v1/incidents` | `IncidentService.create_incident` | `incidents` table (`raw_signal`) | `test_create_incident_success` | **VERIFIED** |
| **REQ-INC-02**: Initial state enforcement (`reported`) | `POST /api/v1/incidents` | `domain/incident.py` (`INITIAL_INCIDENT_STATUS`) | `incidents` table (`status`) | `test_create_incident_success` | **VERIFIED** |
| **REQ-INC-03**: Atomic incident creation audit logging | `POST /api/v1/incidents` | `IncidentService.create_incident` | `audit_events` table (`INCIDENT_CREATED`) | `test_create_incident_success` | **VERIFIED** |
| **REQ-INC-04**: Incident retrieval by unique ID | `GET /api/v1/incidents/{id}` | `IncidentService.get_incident_by_id` | `incidents` table (`id`) | `test_get_incident_by_id` | **VERIFIED** |
| **REQ-INC-05**: Paginated incident collection list | `GET /api/v1/incidents` | `IncidentService.list_incidents` | `incidents` table (`created_at DESC`) | `test_list_incidents_pagination` | **VERIFIED** |
| **REQ-AI-01**: Gemini Multilingual Signal Understanding | `POST /api/v1/incidents/{id}/understand` | `GeminiService.understand_incident_signal` | `GeminiCapacityPool` | `test_understand_incident_success_hinglish` | **VERIFIED** |
| **REQ-AI-02**: Configurable Gemini Model Identifier | `POST /api/v1/incidents/{id}/understand` | `GeminiService` | `settings.GEMINI_MODEL` (`gemini-2.0-flash`) | `test_config.py` | **VERIFIED** |
| **REQ-AI-03**: Persisted AI Understanding Storage | `POST /api/v1/incidents/{id}/understand` | `UnderstandingService` | `incident_understandings` table | `test_understand_incident_success_hinglish` | **VERIFIED** |
| **REQ-AI-04**: Atomic Understanding Audit Trail | `POST /api/v1/incidents/{id}/understand` | `UnderstandingService` | `audit_events` table (`INCIDENT_UNDERSTOOD`) | `test_understand_incident_success_hinglish` | **VERIFIED** |
| **REQ-CTX-01**: OKF v1 Knowledge Base Registry & Validation | N/A | `KnowledgeRegistry` | `knowledge/okf/` (12 documents) | `test_knowledge_registry_and_resolver` | **VERIFIED** |
| **REQ-CTX-02**: Deterministic Entity Resolution | N/A | `EntityResolver` | Alias index & Location Constraints | `test_knowledge_registry_and_resolver` | **VERIFIED** |
| **REQ-CTX-03**: Evidence-Backed Operational Context Assembly | `POST /api/v1/incidents/{id}/context` | `ContextBuilder` | `ContextBuilder.build_context` | `test_assemble_context_endpoint_success` | **VERIFIED** |
| **REQ-CTX-04**: Persisted Context Bundle Storage | `POST /api/v1/incidents/{id}/context` | `ContextService` | `incident_contexts` table | `test_assemble_context_endpoint_success` | **VERIFIED** |
| **REQ-CTX-05**: Atomic Context Assembly Audit Trail | `POST /api/v1/incidents/{id}/context` | `ContextService` | `audit_events` table (`CONTEXT_ASSEMBLED`) | `test_assemble_context_endpoint_success` | **VERIFIED** |
| **REQ-DEC-01**: Laya Decision Input State Builder | N/A | `DecisionInputBuilder` | `DecisionInputBuilder.build_decision_input` | `test_evaluate_decision_success` | **VERIFIED** |
| **REQ-DEC-02**: Typed Operational Decision Primitives (score, choice, noul) | `POST /api/v1/incidents/{id}/decision` | `LayaClient` / `services/laya` | `LayaDecisionPayload` | `test_evaluate_decision_success`, `run_decision_eval.py` | **VERIFIED** |
| **REQ-DEC-03**: Persisted Decision Recommendation Storage | `POST /api/v1/incidents/{id}/decision` | `DecisionService` | `incident_decisions` table | `test_evaluate_decision_success` | **VERIFIED** |
| **REQ-DEC-04**: Prerequisite Enforcement & Missing Context Check | `POST /api/v1/incidents/{id}/decision` | `DecisionService` | Prerequisite Validation (422 Error) | `test_decision_missing_prerequisites_fails` | **VERIFIED** |
| **REQ-DEC-05**: Atomic Decision Generation Audit Trail | `POST /api/v1/incidents/{id}/decision` | `DecisionService` | `audit_events` table (`DECISION_GENERATED`) | `test_evaluate_decision_success` | **VERIFIED** |

---

> **Note**: Implementation completion is verified against internal software automated tests. Customer/field validation occurs separately during CampusOps trial runs.
