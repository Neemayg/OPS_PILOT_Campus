# OpsPilot — System Integration Failure Matrix

## Overview
This failure matrix documents how OpsPilot handles unexpected external dependency failures, invalid state transitions, unauthorized actions, and data gaps. The system guarantees deterministic safety and readable HTTP/terminal errors.

---

## Failure Matrix Table

| Trigger Scenario | Backend Behavior | HTTP Code | Terminal CLI Output | Audit Behavior | Safe Outcome |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Gemini API Unavailable / Timeout** | `GeminiCapacityPool` falls back to deterministic local signal parser | `200 OK` (Fallback) | `AI MODE: DEMO (Deterministic Fallback)` | `INCIDENT_UNDERSTOOD` (mock provider tag) | System remains operational with degraded AI tags |
| **Laya Service Unavailable / Timeout** | System returns deterministic rule-based recommendation fallback | `200 OK` (Fallback) | `AI RECOMMENDATION (Fallback)` | `DECISION_GENERATED` (`laya_fallback`) | No invalid state created; policy evaluation still gates execution |
| **Database Connection Failure** | SQLx transaction fails and rolls back | `500 Internal` / `503 Service` | `Backend error (HTTP 503): Service unavailable` | Transaction rolled back; 0 partial events logged | Data integrity preserved |
| **Missing Mandatory Operational Context** | `ContextBuilder` detects missing OKF resolution | `422 Unprocessable` | `Prerequisite missing or unprocessable input (422)` | No state change | Policy Evaluator blocks `ALLOW` status |
| **Unauthorized Actor Action** | Evaluator checks authority hierarchy (e.g. Student approving task) | `403 Forbidden` | `Permission denied / Unauthorized (403)` | `POLICY_EVALUATED` (`DENY`) | Action blocked; invariant 8 preserved |
| **Policy Conflict** | Contradictory rules match | `422 Unprocessable` / `409` | `Conflict / Invalid state transition (409)` | `POLICY_EVALUATED` (`POLICY_CONFLICT`) | Action blocked; manual escalation required |
| **No Eligible Technician Available** | `AssignmentEngine` finds 0 matching roles for location | `422 Unprocessable` | `Prerequisite missing: No eligible technician` | `TASK_ASSIGNED` failed | Task remains in `open` state for dispatcher intervention |
| **Invalid Task State Transition** | e.g. Attempting to complete an `open` un-assigned task | `409 Conflict` | `Conflict / Invalid state transition (409)` | No state change | Task status unchanged |
| **Incomplete Field Evidence** | `VerificationEngine` checks checklist items | `200 OK` (Eval Result) | `Verification Result: EVIDENCE_INCOMPLETE` | `VERIFICATION_EVALUATED` | Task remains `awaiting_verification`; supervisor signoff blocked |
| **Contradictory Photo/Checklist Evidence** | Gemini detects mismatch (e.g. photo shows active leak) | `200 OK` (Eval Result) | `Verification Result: REWORK_REQUIRED` | `VERIFICATION_EVALUATED` | Supervisor issues rework request (`POST /rework`) |
| **Duplicate Task/Verification Submission** | Idempotency check returns existing record | `200 OK` | Returns existing record | No duplicate events | Idempotency preserved |
