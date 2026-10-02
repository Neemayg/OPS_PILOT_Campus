# Closure Governance & Policy Controls (Phase 26)

## 1. Overview
Incident closure is a protected operational state change in OpsPilot governed by deterministic verification rules and the `POL-201` policy evaluation framework.

## 2. Closure Lifecycle States
- `PROPOSE_CLOSURE`: Initiated when all tasks are complete and verification readiness checks pass.
- `APPROVE_CLOSURE`: Authorized by supervisor after reviewing evidence and deterministic criteria. Incident becomes `RESOLVED` / `CLOSED`.
- `REJECT_CLOSURE`: Supervisor rejects proposal; requests additional evidence or clarification.
- `REQUEST_REWORK`: Work package returned for field rework; asset remains `DEGRADED`.
- `REOPEN`: Reopens closed incident if recurrence signal is verified within 48h observation window.

## 3. Policy Audit Trail
Every closure decision is persisted in `closure_decisions` with:
- `decision_type`
- `decision_maker_id` & `decision_maker_role`
- `rationale`
- `policy_compliance_status`
- `timestamp`
