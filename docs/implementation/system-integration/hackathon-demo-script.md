# OpsPilot — Hackathon Presentation & Demo Script

## Overview
This script provides the exact presenter commands, narration, judge callouts, and fallback procedures for presenting OpsPilot at the hackathon.

---

## Demo Script Steps

### Step 1: System Status & Environment Check
- **Command**: `opspilot status`
- **Presenter Narration**: *"OpsPilot is built on a single authoritative Rust backend core with zero logic in the clients. Let's verify system health and AI provider connections."*
- **What Judge Notifies**: The fast, native Rust response time (<5ms) and dual interface client readiness.

### Step 2: Live Signal Submission & Signal Understanding
- **Command**: `opspilot demo`
- **Presenter Narration**: *"A student reports in natural language: 'Room 204 ka AC leak kar raha hai'. Watch OpsPilot process this through Gemini multimodal understanding."*
- **What Judge Notifies**: Gemini automatically extracts language, entities (Location: Science Hall 204, Asset: HVAC-204), and structured payload.

### Step 3: Operational Context Assembly (OKF)
- **Presenter Narration**: *"OpsPilot queries the Operational Knowledge Base (OKF) to resolve location constraints, active SOP procedures, safety rules, and eligible technicians."*
- **What Judge Notifies**: Operational Context Bundle v1.0.0 is deterministically assembled with zero hallucinations.

### Step 4: Laya Operational Decision Engine
- **Presenter Narration**: *"Our domain microservice, Laya, evaluates operational routing, priority, and escalation risk."*
- **What Judge Notifies**: Laya outputs typed recommendations (`HIGH` priority, `HVAC_TEAM` routing, `requires_approval: false`).

### Step 5: Deterministic Policy Engine Governance
- **Presenter Narration**: *"Before any action occurs, our Deterministic Policy Engine evaluates rule precedence. AI suggests, but code governs."*
- **What Judge Notifies**: Clear visual rule execution trace (`ALLOW`, `Tier Precedence 1: Auth check ✓ MATCH`).

### Step 6: Governed Task Lifecycle & Field Execution
- **Presenter Narration**: *"OpsPilot creates the task, assigns HVAC Technician Dave Miller, and tracks execution state transitions from open -> assigned -> in_progress -> awaiting_verification."*
- **What Judge Notifies**: Strict lifecycle state transitions with zero state skipping.

### Step 7: Field Evidence Upload & Multimodal Verification
- **Presenter Narration**: *"Technician Dave submits repair photo evidence and completed SOP checklist. Gemini analyzes the photo while our Deterministic Verification Engine enforces completion criteria."*
- **What Judge Notifies**: Incident resolution is gated behind Supervisor Verification signoff. Technician completion alone NEVER resolves an incident.

### Step 8: Verified Outcome & Immutable Audit Replay
- **Command**: `opspilot replay OP-XXXXXX`
- **Presenter Narration**: *"Here is our core differentiator: a complete, read-only, 18-event immutable audit replay timeline showing every AI recommendation, policy decision, technician action, and verified outcome."*
- **What Judge Notifies**: The entire causal chain (Incident -> Understand -> Context -> Decision -> Policy -> Task -> Evidence -> Verification -> Outcome -> Replay) is 100% transparent and reproducible.

---

## Presentation Fallbacks
- **If Live Gemini fails**: Run `opspilot demo` (system automatically activates `DEMO_MODE` deterministic parser without erroring).
- **If DB corruption occurs**: Run `opspilot demo reset` to restore clean database state in <1 second.
