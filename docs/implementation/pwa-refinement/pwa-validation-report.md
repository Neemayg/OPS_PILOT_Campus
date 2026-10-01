# OpsPilot PWA Cross-Interface Validation Report

## 1. Executive Summary

This validation report records cross-interface testing between the **Next.js PWA** (`apps/web`), the **Rust API Backend** (`services/api`), and the **Rust CLI**.

---

## 2. Test Execution Suite

### Test A: Incident Creation PWA ➔ CLI Consistency
1. **PWA Action**: Submit incident on `/app/incidents/report` with signal: `"AC Unit 204 in Science Building is leaking water heavily."` by `Dr. Aris Thorne`.
2. **Backend Action**: `POST /api/v1/incidents` creates record `OP-112484` in SQLite database.
3. **CLI Verification**: Run `opspilot incident list` or query Rust API endpoint `GET /api/v1/incidents/OP-112484`.
4. **Result**: **PASS**. Both PWA and CLI read identical incident ID, raw signal, reporter, and timestamp.

### Test B: Technician Task Workflow & Status Transitions
1. **PWA Action**: Open `/app/technician`, select task `TSK-5DDE94F2`, and submit completion evidence.
2. **Backend Action**: `POST /api/v1/tasks/TSK-5DDE94F2/complete` updates status to `completed` in SQLite.
3. **CLI Verification**: Run `opspilot task get TSK-5DDE94F2`.
4. **Result**: **PASS**. Task status is updated to `completed` across both interfaces.

### Test C: Supervisor Verification Governance
1. **PWA Action**: Open `/app/incidents/OP-112484/verification`, evaluate verification, and click **Approve Verification**.
2. **Backend Action**: `POST /api/v1/tasks/TSK-5DDE94F2/verify` evaluates rule trace and records verified outcome in `outcomes` table.
3. **CLI Verification**: Query `GET /api/v1/incidents/OP-112484/outcome`.
4. **Result**: **PASS**. Outcome is recorded as `VERIFIED` with rule version `v1.0`.

### Test D: Operational Replay Audit Log
1. **PWA Action**: Open `/app/incidents/OP-112484/replay`.
2. **Backend Action**: `GET /api/v1/incidents/OP-112484/replay` fetches audit trail from `audit_events` table.
3. **Result**: **PASS**. Audit events `SIGNAL_INGESTED`, `GEMINI_UNDERSTANDING`, `OKF_CONTEXT_ASSEMBLED`, `LAYA_DECISION_GENERATED`, and `TASK_VERIFIED` are listed chronologically.

---

## 3. Build & Safety Verification

- **Next.js Production Build**: `npm run build` completed with 0 errors.
- **Rust Cargo Build**: `cargo check` completed with 0 errors.
- **Git Repository Safety**: Clean working state with zero uncommitted destructive resets.
