# OpsPilot — Slice D Specification: Laya Operational Decision Engine

## 1. Executive Purpose

**Slice D (Laya Operational Decision Engine)** introduces typed operational decision evaluation to OpsPilot. By consuming structured operational state built from **Incident**, **Gemini Understanding**, and **Operational Context Bundle**, Laya evaluates four canonical operational decision primitives (`recommended_priority`, `recommended_routing`, `requires_approval`, `escalation_level`, `confidence`) as recommendations—without mutating canonical incident status or executing un-governed workflow actions.

---

## 2. Decision Primitives & Taxonomy

| Decision Dimension | Primitive Type | Taxonomy Options | Semantics |
| :--- | :--- | :--- | :--- |
| **`recommended_priority`** | Ordinal (`score`) | `LOW`, `NORMAL`, `HIGH`, `CRITICAL` | Proposed operational response urgency. |
| **`recommended_routing`** | Categorical (`choice`) | `HVAC`, `Electrical`, `Plumbing`, `AV_IT`, `General_Facilities` | Target responder team / department. |
| **`requires_approval`** | Probability (`noul`) | `true`, `false` | Recommendation on whether human supervisor approval is required. |
| **`escalation_level`** | Ordinal/Categorical | `NONE`, `SUPERVISOR`, `FACILITIES_MANAGER`, `EMERGENCY` | Target escalation level if unhandled. |

---

## 3. Architecture & Boundary Rules

```text
Incident + Understanding + Context ──► DecisionInputBuilder
                                              │
                                              ▼
                                     Laya Service Boundary
                                 (http://localhost:8001/api/v1/decision)
                                              │
                                              ▼
                                 Server-Side Pydantic Validation
                                              │
                                              ├──► incident_decisions table (Persisted)
                                              └──► audit_events table (DECISION_GENERATED)
```

### Strict Non-Responsibilities & Safety Guarantees
- **Recommendations $\neq$ Facts**: `recommended_priority` does NOT overwrite `incident.priority` or `incident.status`.
- **No Task Dispatch**: Tasks are not assigned to technicians during Slice D.
- **Prerequisite Enforcement**: Attempting decision evaluation without prior Gemini understanding or context bundle returns `422 Unprocessable Entity`.
- **No Direct Frontend Access**: PWA clients and CLI interfaces access Laya exclusively through the FastAPI backend control boundary.

---

## 4. Shared API Contract (`POST /api/v1/incidents/{id}/decision`)

```json
{
  "id": "dec-7f89103a",
  "incident_id": "OP-849204",
  "context_id": "ctx-7f89103a",
  "model_provider": "laya_decision_engine",
  "model_version": "laya-v1.0",
  "preset_version": "v1.0",
  "recommendation": {
    "decision_id": "dec-laya-99a01",
    "recommended_priority": "HIGH",
    "recommended_routing": "HVAC",
    "requires_approval": true,
    "escalation_level": "SUPERVISOR",
    "confidence": 0.94,
    "reasoning": "Evaluated routing 'HVAC' and priority 'HIGH' based on operational state cues."
  },
  "created_at": "2026-09-26T13:00:00.000000+00:00"
}
```

---

## 5. Audit & Persistence

- **`incident_decisions` Table**: Stores `id`, `incident_id`, `context_id`, `model_provider`, `model_version`, `preset_version`, `recommended_priority`, `recommended_routing`, `requires_approval`, `escalation_level`, `confidence`, `reasoning`, `structured_payload`, `created_at`.
- **Alembic Migration**: `0004_slice_d_decision` ([`services/api/alembic/versions/0004_slice_d_decision.py`](file:///Users/neemaysmac/Desktop/_OPS_PILOT/services/api/alembic/versions/0004_slice_d_decision.py)).
- **Audit Event**: Records `DECISION_GENERATED` with `actor_id="system:laya_engine"`.

---

## 6. Verification & Tests Passed

- **`services/api` pytest** (19 passed in 0.22s):
  - `test_evaluate_decision_success`: Verified full pipeline (Incident $\rightarrow$ Understand $\rightarrow$ Context $\rightarrow$ Laya Decision), DB persistence, audit logging, and incident state immutability.
  - `test_decision_missing_prerequisites_fails`: Verified 422 error handling when calling `/decision` without context bundle.
  - `test_decision_nonexistent_incident_404`: Verified 404 error handling for unknown IDs.
- **Laya Evaluation Suite** ([`evals/runners/run_decision_eval.py`](file:///Users/neemaysmac/Desktop/_OPS_PILOT/evals/runners/run_decision_eval.py)):
  - Tested 5 curated operational scenarios across HVAC, AV/IT, Plumbing, Electrical, and Facilities.
  - **Results**: Routing: 100%, Priority: 100%, Approval: 100%, Escalation: 100%.

---

## 7. Definition of Done Checklist

- [x] Laya service boundary operational (`services/laya`)
- [x] `DecisionInputBuilder` constructs compact JSON operational state
- [x] Priority decision evaluated (`score` primitive)
- [x] Routing decision evaluated (`choice` primitive)
- [x] Approval decision evaluated (`noul` primitive)
- [x] Escalation decision evaluated (`choice` primitive)
- [x] Decision confidence preserved
- [x] Pydantic output validation active
- [x] Decision persisted in `incident_decisions` table
- [x] Canonical incident state remains untouched (`reported`)
- [x] Atomic audit event recorded (`DECISION_GENERATED`)
- [x] Model/preset versioning stored (`laya-v1.0`)
- [x] Missing prerequisite handling verified (422 error)
- [x] Evaluation dataset & runner created (100% accuracy)
- [x] OpenAPI spec and JSON schemas updated
- [x] Founder B contract handoff updated
- [x] All 19 tests pass cleanly
- [x] No deterministic policy enforcement / No task assignment / No frontend changes / No fine-tuning / No Git commit or push
