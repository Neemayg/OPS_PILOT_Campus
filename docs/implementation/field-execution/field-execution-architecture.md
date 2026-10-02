# Phase 25 — Field Execution Intelligence & Technician Copilot Architecture

## 1. Executive Summary
Phase 25 bridges the final operational gap at the point of physical work:

```
DISPATCH
→ PREPARE TECHNICIAN
→ GUIDE EXECUTION
→ CAPTURE EVIDENCE
→ DETECT DEVIATION
→ VERIFY
→ UPDATE MEMORY
```

The Technician Copilot provides task-aware, asset-aware, SOP-aware, policy-aware, and evidence-aware guidance to technicians on-site without functioning as a generic chatbot or bypassing authoritative policy boundaries.

## 2. Core Architecture Pipeline

```mermaid
flowchart TD
    A[Dispatched Work Package / Task] --> B[Task Context Pack Generation]
    B --> C[Step-Aware SOP Procedure Guidance]
    C --> D[Multilingual Task Copilot (EN / HI / Hinglish)]
    D --> E[Multimodal Field Evidence Capture]
    E --> F[AI-Assisted Evidence Interpretation]
    F --> G[Deviation Detection & Blocker Flow]
    G --> H[Supervisor Review & Readiness Check]
    H -->|Ready| I[Verification Engine & Verification Truth]
    I --> J[Phase 19 Learning Loop Update]
```

## 3. Key Components

### 3.1 Focused Technician Workspace (`/app/technician`)
- Mobile-first PWA workspace tailored for field use.
- Shows assigned tasks, priority, SLA countdown, asset location, safety constraints, and step-by-step SOP checkboxes.

### 3.2 Task Context Pack
- Aggregates authoritative system records: incident summary, affected asset, current digital state, recent telemetry drift, historical incident recurrence, required SOP steps, safety requirements, required evidence types, and policy constraints.

### 3.3 Task-Aware Multilingual Copilot (English, Hindi, Hinglish)
- Grounded strictly in the task's active SOP (`SOP-HVAC-DRAIN-01`) and safety constraints.
- Answers queries in natural Hindi/Hinglish (e.g., *"Isme pehle drain line check karna hai?"*) referencing specific SOP steps.

### 3.4 Multimodal Evidence & AI Interpretation
- Captures before/after photos, notes, voice notes, and measurements.
- Calculates SHA-256 integrity hashes for proof of work.
- AI-Assisted Evidence Interpretation provides initial findings labeled explicitly as `AI-ASSISTED INTERPRETATION` without replacing authoritative verification rules.

### 3.5 Deviation Detection & Blocker Flow
- Detects execution deviations (e.g., unexpected main riser blockage) and surfaces a structured deviation report.
- Requires supervisor review and approval before work package plan modifications are committed.

### 3.6 Verification Readiness & Learning Loop
- Evaluates `READY_FOR_VERIFICATION` readiness state based on completed steps, evidence completeness, and resolved deviations.
- Execution metrics and unexpected findings feed back into Phase 19 Learning Loop for SOP refinement.

## 4. Invariants
1. **No Autonomous SOP Rewriting**: AI provides guidance grounded in authoritative SOP records; it cannot alter SOP steps or policy rules.
2. **Auditable Step Completion**: Physical task steps require explicit technician action and verified evidence.
3. **Strict Governance**: Field deviations require supervisor approval before modifying approved work packages.
