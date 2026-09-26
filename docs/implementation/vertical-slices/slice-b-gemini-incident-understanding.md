# OpsPilot — Slice B Specification: Gemini Incident Understanding

## 1. Executive Purpose

**Slice B (Gemini Incident Understanding)** attaches structured AI understanding capabilities to existing raw operational signals (`status = reported`). Mediated exclusively through the server-side **Gemini Capacity Pool**, raw unstructured reports (in English, Hindi, or Hinglish) are parsed into validated candidate entities, urgency cues, facts, and missing information parameters—without mutating canonical incident domain fields or invoking downstream decision engines.

---

## 2. Architecture & Boundary Rules

```text
Incident (raw_signal) ──► POST /api/v1/incidents/{id}/understand
                                   │
                                   ▼
                         Gemini Capacity Pool
                                   │
                                   ▼
                       Server-Side Pydantic Validation
                                   │
                                   ├──► incident_understandings table (Persisted)
                                   └──► audit_events table (INCIDENT_UNDERSTOOD)
```

### Strict Non-Responsibilities (Decoupled Boundaries)
- **NO Laya Calls**: Laya operational decision engine is NOT invoked during Slice B.
- **NO State Transitions**: Incident status remains `reported`.
- **NO Domain Field Mutation**: `incident.raw_signal` remains immutable evidence.
- **NO Hardcoded Key Exposure**: Credentials remain server-side in capacity pool.

---

## 3. Shared API Contract (`POST /api/v1/incidents/{id}/understand`)

```json
{
  "id": "und-8a92f03b",
  "incident_id": "OP-849204",
  "model_provider": "google_gemini",
  "model_version": "gemini-1.5-flash",
  "project_id": "project-01",
  "prompt_version": "v1.0",
  "understanding": {
    "incident_id": "OP-849204",
    "summary": "AC leakage reported in Room 204",
    "language": "hinglish",
    "category_candidate": "HVAC",
    "issue_candidate": "water leakage",
    "location_candidate": {
      "raw": "Room 204",
      "normalized": "Room 204"
    },
    "asset_candidate": {
      "raw": "AC",
      "normalized": "AC"
    },
    "people_or_occupancy": [],
    "urgency_cues": ["leakage_or_fluid_flow"],
    "environmental_cues": ["water on floor"],
    "extracted_facts": ["Room 204 ka AC leak kar raha hai"],
    "missing_information": ["technician_contact", "exact_serial_number"],
    "confidence": 0.92
  },
  "created_at": "2026-09-26T12:30:00.000000+00:00"
}
```

---

## 4. Audit & Persistence

- **`incident_understandings` Table**: Stores provider, version, project ID, structured payload JSON, confidence, and timestamps.
- **`audit_events` Table**: Records `INCIDENT_UNDERSTOOD` event atomically with `actor_id="system:gemini"`.

---

## 5. Verification & Tests Passed

Automated test suite (`services/api/tests/test_understanding.py`):
- `test_understand_incident_success_hinglish`: Verified Hinglish parsing ("Room 204 ka AC leak kar raha hai"), structured extraction, DB persistence, and audit logging.
- `test_get_latest_understanding`: Verified fetching latest stored understanding record by incident ID (`GET /api/v1/incidents/{id}/understand`).
- `test_understand_nonexistent_incident_returns_404`: Verified 404 error handling.

Evaluation dataset created at [`evals/datasets/incident_understanding_eval.json`](file:///Users/neemaysmac/Desktop/_OPS_PILOT/evals/datasets/incident_understanding_eval.json).

---

## 6. Definition of Done Checklist

- [x] Gemini service callable through backend (`GeminiService.understand_incident_signal`)
- [x] Structured output schema defined (`IncidentUnderstanding`)
- [x] Server-side Pydantic validation active
- [x] Understanding persisted in `incident_understandings` table
- [x] Original raw signal remains untouched
- [x] Gemini metadata (provider, version, project_id) recorded
- [x] Atomic audit event recorded (`INCIDENT_UNDERSTOOD`)
- [x] Multilingual (Hindi/Hinglish) parsing verified
- [x] Provider failures handled cleanly with fallback parser
- [x] `POST /api/v1/incidents/{id}/understand` & `GET /api/v1/incidents/{id}/understand` working
- [x] OpenAPI spec and JSON schemas updated
- [x] All 14 tests pass cleanly
- [x] Evaluation fixture dataset created
- [x] Founder B sync updated
- [x] No Laya integration / No OKF retrieval
