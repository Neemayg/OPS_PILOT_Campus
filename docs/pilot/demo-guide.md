# Canonical Pilot Demo Guide — OpsPilot Phase 12

## Demo Purpose
Demonstrate the single repeatable closed-loop operational story:
**Messy Signal $\rightarrow$ AI Understanding $\rightarrow$ OKF Context $\rightarrow$ Laya Decision $\rightarrow$ Policy Governance $\rightarrow$ Field Action $\rightarrow$ Offline Evidence $\rightarrow$ Verification $\rightarrow$ Outcome Memory.**

---

## Visual Distinction: LIVE BACKEND vs DEMO FALLBACK

- **`LIVE BACKEND` (Green Pulsing Pill)**: PWA connected to active Rust Axum Core backend (`http://localhost:8000`).
- **`DEMO FALLBACK` (Amber Pill)**: PWA operating on client-side state when backend is unreachable.

---

## Step-by-Step Demonstration Protocol

### Step 1: Demo State Initialization
- **Action**: Click `RESET DEMO` button in PWA Dashboard or run CLI:
  ```bash
  opspilot demo reset
  ```
- **Verification**: Database seeds canonical incident `OP-2048` and asset `AC-204`.

### Step 2: Signal Reporting
- **Action**: Navigate to `/app/incidents/report`.
- **Input**: Enter raw signal: *"Block B Floor 2 Room 204 ka AC-204 water leak ho raha hai paani carpet par gir raha hai"*.
- **Submit**: Click `Submit Operational Incident`.

### Step 3: Inspect Understanding & Context
- **Action**: Open incident details `/app/incidents/[id]`.
- **View**:
  - **Gemini Understanding**: Extracted asset `AC-204`, location `Block B, Room 204`.
  - **OKF Context**: View past maintenance history (2 prior drainage leaks) and SOP procedure.

### Step 4: Inspect Typed Decision & Deterministic Policy
- **Action**: View Decision & Policy tabs.
- **Observe**: Laya recommends `Priority: P1`, routing to `HVAC Team`. Policy Engine mandates `Supervisor Approval Required`.

### Step 5: Field Technician Action & Offline Evidence
- **Action**: Open `/app/technician`. Select assigned task.
- **Simulate Offline**: Disconnect network $\rightarrow$ Click `Start Work` $\rightarrow$ Click `Add Evidence` $\rightarrow$ Enter repair note $\rightarrow$ Click `Complete Task`.
- **Observe**: Task updates locally to `PENDING_SYNC`. Topbar displays `PENDING SYNC (2)`.

### Step 6: Reconnect & Sync Drain
- **Action**: Reconnect network $\rightarrow$ Click `PENDING SYNC` badge in Topbar.
- **Observe**: Sync Engine replays operations via Axum API. Status transitions to `CONFIRMED_SERVER`.

### Step 7: Supervisor Verification & Memory Outcome
- **Action**: Navigate to `/app/incidents/[id]/verification`.
- **Verify**: Click `Verify Resolution`. Select `RESOLVED`.
- **Observe**: Closed outcome recorded. Asset memory for `AC-204` updated with verified history.
- **CLI Proof**: Run `opspilot memory AST-HVAC-204` to prove CLI and PWA share identical authoritative state.
