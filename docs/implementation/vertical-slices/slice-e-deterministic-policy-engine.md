# Slice E — Deterministic Policy Engine Specification

## 1. Purpose & Core Governance Boundary

The Deterministic Policy Engine governs AI recommendations produced by Gemini and Laya. It evaluates organizational policies, risk tiers, and actor permissions to determine whether proposed operational actions are permitted, require supervisor approval, or must be escalated/denied.

The Policy Engine is strictly **deterministic, pure, auditable, and versioned**. AI model output is treated as unconfirmed proposals and can **never** override policy constraints or elevate actor permissions.

---

## 2. Two-Stage Evaluator Architecture (Authorization Hardening Gate)

To prevent any possible short-circuit bug where `ALLOW` might fire before authorization is validated, the `PolicyEvaluator` is implemented as a **Two-Stage Evaluator**:

```text
INPUT
  │
  ▼
STAGE 1: HARD SAFETY & AUTHORIZATION GATE (IMMUTABLE GUARD)
  ├─ 1. Safety & Tier 3 Gate (is_safety_critical / is_tier3_action) ──► ESCALATE
  ├─ 2. Action Vocabulary & Routing Gate ────────────────────────────► CLARIFICATION_REQUIRED
  └─ 3. Actor Authorization Gate (actor_auth < required_auth) ────────► DENY (EARLY RETURN!)
  │
  ▼ (Only if Stage 1 passes)
STAGE 2: OPERATIONAL POLICY CONSTRAINTS & GOVERNANCE
  ├─ 4. Missing Mandatory Context Gate ──────────────────────────────► CLARIFICATION_REQUIRED
  ├─ 5. Low AI Confidence Gate (< 0.70) ─────────────────────────────► REQUIRES_APPROVAL
  ├─ 6. High Priority / Approval Gate ───────────────────────────────► REQUIRES_APPROVAL
  └─ 7. Normal Operational Allow ────────────────────────────────────► ALLOW
```

### Why Authorization Cannot Be Bypassed:
In Stage 1, before any Stage 2 governance check can execute or evaluate `ALLOW`, `POL-CAMPUSOPS-AUTH-001` validates the actor's authority against the required authority level for the proposed action. If the actor lacks authority, `PolicyEvaluator` returns `DENY` **immediately**. It is physically impossible for execution to reach Stage 2 or return `ALLOW` for an unauthorized actor under any condition.

---

## 3. Finite Action Vocabulary & Risk Tiers

### Action Vocabulary (`ActionVocabulary`)
- `VIEW_INCIDENT` (Required Authority: `STUDENT`)
- `REQUEST_CLARIFICATION` (Required Authority: `STUDENT`)
- `CREATE_TASK` (Required Authority: `TECHNICIAN` / `SUPERVISOR` if high priority)
- `ASSIGN_TASK` (Required Authority: `TECHNICIAN`)
- `NOTIFY_ASSIGNEE` (Required Authority: `TECHNICIAN`)
- `ESCALATE_INCIDENT` (Required Authority: `SUPERVISOR`)
- `CLOSE_INCIDENT` (Required Authority: `SUPERVISOR`)

### Risk Tier Architecture (`RiskTier`)
- **Tier 0**: Suggestion / Telemetry only.
- **Tier 1**: Reversible low-risk actions (`VIEW_INCIDENT`, `REQUEST_CLARIFICATION`).
- **Tier 2**: Standard operational workflow actions requiring valid authority (`CREATE_TASK`, `ASSIGN_TASK`, `NOTIFY_ASSIGNEE`).
- **Tier 3**: High-risk / Safety-critical actions (`CLOSE_INCIDENT`, hazardous repair, financial commitment). Autonomous execution is **strictly prohibited**.

---

## 4. Typed Policy Evaluation Results (`PolicyResult`)

1. **`ALLOW`**: Action is fully permitted under current actor authority and policy rules.
2. **`REQUIRES_APPROVAL`**: Action requires explicit supervisor or manager approval before execution.
3. **`DENY`**: Action is explicitly prohibited due to authority insufficiency or policy prohibition.
4. **`ESCALATE`**: Action involves critical safety hazards or Tier 3 risk and requires immediate escalation.
5. **`CLARIFICATION_REQUIRED`**: Unresolved entities, unknown routing, or ambiguous context require clarification.
6. **`POLICY_CONFLICT`**: Unresolvable conflict between active policy rules (fails safe).
7. **`POLICY_UNAVAILABLE`**: Policy evaluation engine or version is offline/missing.

---

## 5. Machine-Readable Rule Trace

Every evaluation generates an explicit, machine-readable rule trace array:
```json
{
  "rule_id": "POL-CAMPUSOPS-AUTH-001",
  "description": "Validate Actor Authority Level Against Required Level",
  "condition": "actor_authority >= required_authority",
  "observed": "actor_auth=Student, req_auth=Technician",
  "matched": true,
  "effect": "DENY",
  "required_authority": "TECHNICIAN"
}
```

---

## 6. Persistence & Audit

- **Table**: `incident_policy_evaluations`
- **Audit Event**: `POLICY_EVALUATED` (emitted atomically with evaluation persistence).

---

## 7. Mandatory Invariants (100% Verified by Tests)

1. Policy evaluation cannot create tasks or execute workflows.
2. Policy evaluation cannot alter canonical incident status (`reported`).
3. Policy evaluation cannot mutate Laya decisions or Gemini understanding.
4. Unknown actions cannot become permitted.
5. Policy conflict fails safe (cannot produce `ALLOW`).
6. Missing mandatory context cannot produce `ALLOW`.
7. Tier 3 actions cannot become autonomous (`ALLOW`).
8. Model outputs cannot elevate actor authority.
9. Deterministic reproducibility: Same input + policy version = identical output.
10. Evaluation persistence and audit logging are 100% atomic.
11. **INVARIANT 11**: No unauthorized actor can ever receive `ALLOW` for any action.
