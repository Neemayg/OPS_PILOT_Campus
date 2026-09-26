# OpsPilot — Slice C Specification: Operational Context Engine

## 1. Executive Purpose

**Slice C (Operational Context Engine)** reconstructs the evidence-backed organizational operational context surrounding an incident. By integrating Open Knowledge Format (**OKF v1**) items, deterministic **Entity Resolution**, and graph-relationship traversal, OpsPilot transforms AI candidate phrases into confirmed, traceable context bundles—combining locations, assets, SOPs, policies, vendor dependencies, personnel, and historical incident precedents without relying on embeddings or third AI models.

---

## 2. Gemini Configuration Audit

- **Audit Result**: Identified that Gemini model version was previously hardcoded in `gemini.py`.
- **Refactoring Action**: Centralized active Gemini model configuration into `app/core/config.py` (`settings.GEMINI_MODEL`, defaulting to `"gemini-2.0-flash"`).
- **Diagnostics**: Added `model_version` field to backend `/health` endpoint telemetry.

---

## 3. Architecture & Context Bundle Pipeline

```text
Incident + Gemini Understanding ──► POST /api/v1/incidents/{id}/context
                                              │
                                              ▼
                                    EntityResolver (Deterministic)
                                    - Room 204 -> okf:location:room-204 (RESOLVED)
                                    - AC (Location-Constrained) -> okf:asset:ac-204 (RESOLVED)
                                              │
                                              ▼
                                    Relationship Graph Traversal
                                    - Room 204 -> Block B
                                    - AC-204 -> Daikin Vendor / HVAC Team / Arjun
                                    - Category HVAC -> SOP-HVAC-04 -> POL-OPS-02
                                    - AC-204 -> OP-101 (Historical Record)
                                              │
                                              ▼
                                    ContextBuilder Assembly
                                    - Relevant Facts & Evidence Provenance
                                    - Temporal Metadata & Explicit Uncertainties
                                              │
                                              ▼
                                   incident_contexts table + Audit Log (CONTEXT_ASSEMBLED)
```

---

## 4. Shared API Contract (`POST /api/v1/incidents/{id}/context`)

```json
{
  "id": "ctx-7f89103a",
  "incident_id": "OP-849204",
  "context_version": "v1.0",
  "knowledge_version": "okf-v1-a9f2c140",
  "context": {
    "incident_id": "OP-849204",
    "context_version": "v1.0",
    "knowledge_version": "okf-v1-a9f2c140",
    "resolved_entities": [
      {
        "candidate_raw": "Room 204",
        "entity_type": "location",
        "resolved_entity_id": "okf:location:room-204",
        "resolution_status": "resolved",
        "confidence": 1.0,
        "evidence": ["exact_alias_match:Room 204"]
      },
      {
        "candidate_raw": "AC",
        "entity_type": "asset",
        "resolved_entity_id": "okf:asset:ac-204",
        "resolution_status": "resolved",
        "confidence": 0.98,
        "evidence": ["location_constrained_alias_match:okf:asset:ac-204->okf:location:room-204"]
      }
    ],
    "relationships": [
      { "subject": "okf:asset:ac-204", "rel": "LOCATED_IN", "object": "okf:location:room-204" },
      { "subject": "okf:asset:ac-204", "rel": "SERVICED_BY_VENDOR", "object": "okf:vendor:coolair" },
      { "subject": "okf:procedure:ac-leakage", "rel": "GOVERNED_BY", "object": "okf:policy:maintenance-priority" }
    ],
    "procedures": [
      {
        "id": "okf:procedure:ac-leakage",
        "title": "AC Water Leakage Standard Operating Procedure (SOP-HVAC-04)",
        "sop_code": "SOP-HVAC-04",
        "steps": [
          "Isolate electrical power switch to prevent short circuits if water is near wiring.",
          "Place absorbent mats or bucket underneath drip tray.",
          "Inspect condensate drain pipe for blockages or ice buildup."
        ]
      }
    ],
    "policies": [
      {
        "id": "okf:policy:maintenance-priority",
        "title": "Campus Incident Escalation and Maintenance Priority Policy (POL-OPS-02)",
        "policy_code": "POL-OPS-02",
        "rules": [
          {
            "condition": "Active water leakage near electrical equipment or occupied classroom during lectures",
            "clause": "Escalate to HIGH priority; dispatch within 30 minutes."
          }
        ]
      }
    ],
    "people": [
      { "id": "okf:person:arjun", "title": "Arjun Sharma", "role": "technician" },
      { "id": "okf:person:hvac-team", "title": "HVAC Maintenance Team", "role": "operational_team" }
    ],
    "assets": [
      { "id": "okf:asset:ac-204", "title": "AC-204 Split Air Conditioner", "brand": "Daikin", "model": "FTKF50U" }
    ],
    "history": [
      { "id": "okf:history:op-101", "title": "Historical Incident Record OP-101", "summary": "Cleared condensate drain hose blockage and washed air filter." }
    ],
    "evidence": [
      {
        "source_id": "okf:location:room-204",
        "source_path": "knowledge/okf/locations/room-204.json",
        "source_version": "2026-01-12T10:00:00Z",
        "excerpt": "Room 204: Lecture room on 2nd Floor of Block B"
      }
    ],
    "uncertainties": [
      "technician_contact",
      "exact_serial_number"
    ]
  },
  "created_at": "2026-09-26T12:55:00.000000+00:00"
}
```

---

## 5. Audit & Persistence

- **`incident_contexts` Table**: Stores `id`, `incident_id`, `context_version`, `knowledge_version`, `resolved_entities`, `relationships`, `relevant_facts`, `procedures`, `policies`, `people`, `assets`, `history`, `evidence`, `uncertainties`, `structured_payload`, and `created_at`.
- **Alembic Migration**: `0003_slice_c_context` ([`services/api/alembic/versions/0003_slice_c_context.py`](file:///Users/neemaysmac/Desktop/_OPS_PILOT/services/api/alembic/versions/0003_slice_c_context.py)).
- **Audit Event**: Records `CONTEXT_ASSEMBLED` with `actor_id="system:context_engine"`.

---

## 6. Verification & Tests Passed

Automated test suite (`services/api/tests/test_context.py`):
- `test_knowledge_registry_and_resolver`: Verified OKF registry loading, exact location matching (`room-204`), location-constrained asset resolution (`ac-204`), and unresolved candidate handling.
- `test_assemble_context_endpoint_success`: Verified full context assembly endpoint (`POST /api/v1/incidents/{id}/context`), graph relationship traversal, SOP/Policy linkage, provenance evidence formatting, latest retrieval (`GET`), and audit event logging.
- **Eval Fixture**: Created [`evals/datasets/context_engine_eval.json`](file:///Users/neemaysmac/Desktop/_OPS_PILOT/evals/datasets/context_engine_eval.json) with 3 evaluation scenarios.

---

## 7. Definition of Done Checklist

- [x] OKF schema v1 reused and validated across 12 knowledge documents
- [x] Demo knowledge set created with coherent graph relationships
- [x] `KnowledgeRegistry` implements document scanning, indexing, and provenance tracking
- [x] `EntityResolver` implements exact matching, alias matching, and location-constrained resolution
- [x] Ambiguous & unresolved candidates explicitly preserved as uncertainties
- [x] Graph relationship traversal retrieves related locations, assets, SOPs, policies, vendors, personnel, and history
- [x] `ContextBuilder` assembles evidence-backed `OperationalContext`
- [x] Provenance source paths, IDs, and timestamps preserved
- [x] `POST /api/v1/incidents/{id}/context` & `GET /api/v1/incidents/{id}/context` endpoints operational
- [x] Atomic `CONTEXT_ASSEMBLED` audit event recorded
- [x] All 16 backend unit/integration tests pass cleanly
- [x] Gemini active model configured via settings (`GEMINI_MODEL: gemini-2.0-flash`)
- [x] OpenAPI spec and JSON schemas updated
- [x] Founder B handoff updated
- [x] No Laya calls / No priority decision / No task assignment / No 3rd AI model / No vector DB / No frontend changes
