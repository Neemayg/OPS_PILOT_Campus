# Slice G: Field Execution + Evidence / Verification

## Purpose
Slice G bridges the operational transition between **ACT** (field execution) and **PROVE** (verification and resolution). It allows a technician to submit multimodal evidence (photos, SOP checklists, notes) for a completed task (`awaiting_verification`), analyzes evidence using Gemini, evaluates completion criteria via a deterministic Verification Engine, and enforces supervisor approval before transitioning an incident to `resolved`.

The fundamental product principle of Slice G is:
- Technician saying "Done" is **NOT** sufficient evidence.
- A Task being `completed` is **NOT** equivalent to `verified`.
- Incident resolution requires explicit, auditable outcome verification.

---

## Architecture & Flow
```
TASK (in_progress / awaiting_verification)
  ↓
EVIDENCE SUBMISSION (Photo, Checklist, Note)
  ↓
LOCAL EVIDENCE STORAGE (SHA256 Checksum & Path Sanitization)
  ↓
GEMINI EVIDENCE ANALYZER (Multimodal Observations & Contradictions)
  ↓
DETERMINISTIC VERIFICATION ENGINE (Rule Evaluation & Precedence Gate)
  ↓
VERIFICATION OUTCOME (EVIDENCE_INCOMPLETE / READY_FOR_APPROVAL / REWORK_REQUIRED)
  │
  ├── [REWORK_REQUIRED] ──> Task status reverts to in_progress (Preserves causal chain)
  │
  └── [READY_FOR_APPROVAL] ──> Supervisor Signoff (POST /verify)
                                    │
                                    ├── Task status ──> verified
                                    └── Incident status ──> RESOLVED
```

---

## Evidence Domain Model
- `id`: Unique evidence identifier (`EV-XXXXXXXX`)
- `task_id`: Linked Task ID
- `incident_id`: Linked Incident ID
- `submitted_by`: Submitting technician ID
- `evidence_type`: `PHOTO`, `NOTE`, `CHECKLIST`, `DOCUMENT`
- `storage_reference`: Local storage relative path
- `mime_type`: Validated MIME type (`image/jpeg`, `image/png`, `image/webp`, `application/json`, `text/plain`)
- `file_size`: File byte length (max 10MB)
- `checksum`: SHA256 content hash
- `submitted_at`: Timestamp
- `metadata`: JSON object containing structured checklist items or notes
- `status`: `submitted` → `analyzed`

*Evidence Immutability*: Evidence records are immutable once written. New submissions produce a new version/record.

---

## File Storage Abstraction
Implemented via `EvidenceStorage` trait and `LocalEvidenceStorage` provider:
- Base path: `data/uploads/{incident_id}/{task_id}/{evidence_id}_{sanitized_filename}`
- Directory `data/uploads/` is strictly `.gitignore`d.
- Path traversal protection enforces filename sanitization.

---

## Gemini Evidence Analysis
`GeminiEvidenceAnalyzer` provides multimodal evidence interpretation:
- `observations`: Visual/textual facts detected (e.g. "AC unit visible")
- `completion_cues`: Visual evidence supporting repair (e.g. "No active water leak detected")
- `risk_cues`: Safety risks detected (e.g. "Electrical hazard")
- `contradictions`: Inconsistencies (e.g. "Note states dry but moisture detected")
- `confidence`: Confidence score (`0.0` – `1.0`)

*Untrusted AI Rule*: Gemini analysis output is treated as untrusted data input to the deterministic Verification Engine; it does not directly mutate task/incident status.

---

## Deterministic Verification Engine
`VerificationEngine` evaluates completion criteria deterministically with strict precedence:
1. **Safety / Risk Gate**: Safety-critical tasks require supervisor verification signoff.
2. **Missing Evidence Check**: Rejects evaluation if required photo or checklist is missing (`EVIDENCE_INCOMPLETE`).
3. **Checklist Validation**: Verifies mandatory SOP checklist items are 100% completed (`EVIDENCE_INCOMPLETE`).
4. **Contradiction Detection**: Rejects verification if evidence analysis reports contradictions (`REWORK_REQUIRED`).
5. **Supervisor Signoff Gate**: Requires explicit supervisor approval for verified closure (`READY_FOR_APPROVAL`).

---

## Rework Path
- When verification detects missing criteria or contradictions, supervisor or engine requests rework.
- Task status transitions `awaiting_verification` → `in_progress`.
- Technician receives task back without creating a new incident, preserving complete historical attempts.

---

## Incident Resolution Gate
- Technician completing a task transitions task to `awaiting_verification`. Incident status remains `reported`.
- Gemini photo analysis does **NOT** resolve incident.
- ONLY `POST /api/v1/tasks/{id}/verify` executed by an authorized Supervisor (`Supervisor`, `FacilitiesManager`, `EmergencyManager`, `System`) updates Task to `verified` and Incident to `resolved`.

---

## API Endpoints
- `POST /api/v1/tasks/{id}/evidence`: Upload evidence (photo base64, note text, checklist JSON)
- `GET /api/v1/tasks/{id}/evidence`: List submitted task evidence
- `GET /api/v1/evidence/{id}`: Fetch evidence details & analysis
- `POST /api/v1/tasks/{id}/verification`: Evaluate verification rules
- `POST /api/v1/tasks/{id}/verify`: Supervisor approve verification & resolve incident
- `POST /api/v1/tasks/{id}/rework`: Request technician rework

---

## Verification & Test Execution
- **Rust Unit & Integration Tests**: 25/25 test cases passing cleanly in `services/api` (`cargo test`), covering Slice G verification, resolution gate, upload validation, rework flow, and immutability.
- **Evaluation Dataset**: `evals/datasets/verification_eval.json` with 25 fixed test cases.

---

## Out of Scope
- Predictive maintenance & MTTR analytics dashboards
- Third-party computer vision models / fine-tuning
- External cloud S3 storage / WhatsApp messaging
- Next.js web UI modifications (`apps/web/`)
- CLI command additions (`tools/cli/`)
