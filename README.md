<div align="center">
  <img src="UI_ASSETS/opspilot_banner.jpg" alt="OpsPilot Banner" width="100%" />

  <br />
  <br />

  <b>Operational Intelligence & Execution for the Physical World</b>
  <br />
  <br />
  
  <p>
    Turning raw physical-world telemetry into governed, verifiable execution and operational memory.
  </p>
  
  <br />
  
  <div>
    <img src="https://img.shields.io/badge/Status-Active-brightgreen?style=flat-square" alt="Status" />
    <img src="https://img.shields.io/badge/License-MIT-blue?style=flat-square" alt="License" />
    <img src="https://img.shields.io/badge/Platform-Cross--Platform-gray?style=flat-square" alt="Platform" />
  </div>

  <br />
  
  <p>Built by <b>Synapse Innovators</b> (Neemay Gupta & Lakshay Sharma)</p>
</div>

---

## Quick Project Snapshot

| Attribute | Value |
| :--- | :--- |
| **Product** | OpsPilot |
| **Team** | Synapse Innovators |
| **Members** | Neemay Gupta, Lakshay Sharma |
| **Phase Status** | **Phase 16 — Predictive Operations & Command Center** |
| **Command Center** | Unified Operations Overview (`/app`) with Proactive Risk Signals & Hotspots |
| **Predictive Engine** | Deterministic Recurrence Engine, Asset Risk Scoring, SLA Risk Alerts |
| **Production Identity** | OIDC / Keycloak Integration (`OPSPILOT_AUTH_MODE=oidc`) |
| **Live Intake Adapters** | Customer Email, WhatsApp Business API, Custom Webhooks |
| **Backend Core** | Rust (Axum, Tokio, SQLx) |
| **Frontend** | Next.js PWA Operations Command Center (`/app`) |
| **CLI** | Rust |
| **AI Understanding** | Gemini 2.0 Flash |
| **AI Decision Engine** | Laya (Isolated Python Service) |
| **Knowledge Model** | Open Knowledge Format (OKF) |
| **Database** | PostgreSQL + PgBouncer |
| **API Boundary** | Rust HTTP API |
| **Interfaces** | PWA + CLI + WhatsApp + Email |

---

## The Problem

Operational environments (campuses, facilities, industrial sites) are chaotic. They generate unstructured reports, incomplete information, and fragmented context across disconnected systems. Traditional ticketing systems rely on manual routing and human guesswork. 

Merely adding an "AI chatbot" on top of this chaos is insufficient. Organizations do not just need a language model to guess what to do; they need a system that can **understand** the mess, enforce **policy**, execute **workflow**, verify **evidence**, and build institutional **memory**.

**OpsPilot closes the operational loop.**

---

## The OpsPilot Solution (Closed-Loop Workflow)

OpsPilot processes every operation through a rigorous, causal lifecycle:

1. **Signal** — Raw, unstructured operational input is received.
2. **Understand** — Gemini transforms unstructured input into structured understanding.
3. **Context** — OKF machinery connects the signal with operational entities, procedures, policies, history, and provenance.
4. **Decide** — Laya produces typed operational recommendations.
5. **Govern** — The deterministic policy engine determines what is allowed, requires approval, must be escalated, or must be blocked.
6. **Act** — Workflow/task execution operates through backend-controlled state transitions.
7. **Verify** — Evidence and deterministic verification determine whether the work is actually complete.
8. **Outcome** — Verified completion produces an operational outcome.
9. **Memory** — Audit replay, operational history, and metrics retain what happened and what the organization can learn from it.

---

## Why OpsPilot is Different

- **AI is not the authority:** AI outputs are proposals and analysis.
- **Policy is deterministic:** Authorization and operational safety are enforced via strict Rust code outside the model.
- **Execution is controlled:** Workflow state transitions are owned purely by the backend.
- **Verification is separate:** Task completion does not automatically equal verified closure.
- **Memory is first-class:** The system natively retains outcomes, audit history, event replay, and operational reliability metrics.
- **Multiple interfaces share one backend:** Both the Next.js PWA and the Rust CLI operate on the exact same authoritative system.

---

## Architecture

```mermaid
graph TD
    subgraph Interfaces["Interfaces"]
        PWA["Next.js PWA"]
        CLI["Rust CLI"]
    end

    subgraph Core["Rust OpsPilot Core"]
        API["API / HTTP Handlers"]
        Policy["Deterministic Policy Engine"]
        Workflow["Workflow & State Engine"]
        Verify["Verification Engine"]
        Memory["Outcome & Memory Engine"]
        
        API --> Policy
        Policy --> Workflow
        Workflow --> Verify
        Verify --> Memory
    end

    subgraph Intelligence["Intelligence"]
        Gemini["Gemini: Understand"]
        Laya["Laya: Decide"]
        OKF["Knowledge / Context"]
    end

    subgraph Persistence["Persistence"]
        DB[("PostgreSQL")]
    end

    PWA --> API
    CLI --> API
    API <--> OKF
    API <--> Gemini
    API <--> Laya
    Workflow <--> DB
    Memory <--> DB
```

---

## Graph & Operational Context

OpsPilot includes a graph-oriented context model utilizing the Open Knowledge Format (OKF). This ensures that operational decisions are made with deep situational awareness, not in isolation.

### Current Implementation vs Planned Capabilities

| Capability | Status | Description |
| :--- | :--- | :--- |
| **Entity Representation** | Implemented | Assets, Locations, People, Teams, and Policies exist as structured backend entities. |
| **Context Assembly** | Implemented | OKF bundles current state, history, and relevant procedures for incidents. |
| **Provenance & History** | Implemented | Verified outcomes are historically tied back to Assets and Locations. |
| **Graph Visualization** | Implemented | Lightweight DOM-based operational topology rendering in the PWA. |
| **Advanced Graph Reasoning** | Planned | Autonomous, multi-hop semantic reasoning across complex facility topologies. |

*(Note: We do not currently use a dedicated graph database or vector database; context assembly is achieved deterministically through structured OKF relationship fetching).*

---

## AI Architecture

### 1. Gemini — Understand
Responsible for natural-language and multimodal understanding. Used for:
- Structured signal extraction
- Issue categorization
- Evidence analysis (images/notes)
**Gemini never dictates policy or executes workflow.**

### 2. Laya — Decide
An isolated decision engine that receives structured context from the Rust backend. Laya produces typed operational decisions:
- Priority routing
- Approval requirements
- Escalation paths
- Confidence scoring
**Laya does not directly mutate authoritative state.**

### 3. Deterministic Core (Rust)
The Rust backend is the ultimate authority. It owns:
- State transitions & workflow
- Policy & safety authorization
- Verification criteria
- Persistence & metrics

---

## Governance & Trust Model

```text
AI proposes → Context informs → Policy governs → Workflow executes → Evidence proves → Human approval closes
```

OpsPilot relies on a multi-tier trust model. Protected actions (such as dispatching technicians or closing critical incidents) must clear the two-stage **Policy Engine** and generally require deterministic human approval (e.g., Supervisor override) before the workflow proceeds.

---

## Core Capabilities

- **Incident Reporting:** Structured ingestion of operational issues.
- **AI Understanding & Decisioning:** Extraction of entities and typed resolution paths.
- **Policy Evaluation:** Deterministic rules dictating approvals and SLA.
- **Task Management:** Lifecycle control for Technician field execution.
- **Evidence Verification:** Multimodal evidence capture linked to strict closure criteria.
- **Audit Replay:** Second-by-second chronological recreation of the incident lifecycle.
- **Operational Memory:** Asset-level retention of past outcomes and reliability issues.

---

## User Interfaces

### 1. Next.js PWA
The operational user experience. Views include:
- Dashboard (Metrics)
- Incident Queues & Detail (Context, Policy, Decision)
- Verification & Rework Control
- Technician Task Execution
- Operational Graph
- Audit Replay & Analytics

### 2. Rust CLI
The control-plane operator interface. Available commands:
- `opspilot status`
- `opspilot incident [list | inspect | understand]`
- `opspilot context [assemble]`
- `opspilot decision [generate]`
- `opspilot policy [evaluate]`
- `opspilot task [list | approve | assign | start | complete]`
- `opspilot evidence [submit]`
- `opspilot verification [verify]`
- `opspilot outcome [view]`
- `opspilot replay [incident-id]`
- `opspilot memory [asset-id]`
- `opspilot metrics`
- `opspilot demo [reset]`

---

## End-to-End Workflow Example

1. **Report Incident:** User reports a broken HVAC unit.
2. **Understand:** Gemini extracts Asset `AC-204` and Issue `Thermostat failure`.
3. **Assemble Context:** OKF pulls `AC-204` maintenance history and HVAC SOPs.
4. **Generate Decision:** Laya recommends `Priority: P2`, routing to `HVAC Team`.
5. **Evaluate Policy:** Rust engine mandates `Supervisor Approval Required` due to P2 cost limits.
6. **Create Task:** Task is created in `pending_approval`.
7. **Approve & Assign:** Supervisor approves; Technician accepts.
8. **Submit Evidence:** Technician uploads a photo of the repaired thermostat.
9. **Verify:** Supervisor reviews evidence and verifies completion.
10. **Record Outcome:** `RESOLVED` outcome is permanently bound to `AC-204`.

---

## Repository Structure

```text
OpsPilot/
├── apps/
│   └── web/                 # Next.js PWA & UI
├── services/
│   ├── api/                 # Rust Backend (Core API, Policy, Workflow)
│   └── laya/                # Python Decision Engine
├── tools/
│   └── cli/                 # Rust Operator CLI
├── packages/
│   ├── contracts/           # Shared API Contracts & Markdown specs
│   └── ui/                  # Shared UI components
├── knowledge/               # OKF Context definitions
├── data/                    # Seed data
├── evals/                   # Evaluation fixtures
├── tests/                   # Backend Integration Tests
└── docs/                    # Deep Architecture & Implementation Documentation
```

---

## Technology Stack

| Component | Technology |
| :--- | :--- |
| **Backend API** | Rust, Axum, Tokio, SQLx |
| **Database** | PostgreSQL |
| **Frontend** | Next.js, React, Tailwind CSS |
| **Language** | TypeScript, Rust, Python |
| **AI Integration** | Google Gemini |

---

## Prerequisites

- Git
- Rust / Cargo
- Node.js (v18+) & npm
- Python (v3.10+)
- PostgreSQL (or local SQLite configured for dev)

---

## Quick Start

### 1. Clone & Setup
```bash
git clone https://github.com/Neemayg/OPS_PILOT_Campus.git
cd OPS_PILOT_Campus
```

### 2. Start the Rust Backend
```bash
cd services/api
cargo run
# API listens on http://localhost:8000
```

### 3. Start the Frontend PWA
```bash
cd apps/web
npm install
npm run dev
# PWA available at http://localhost:3000
```

### 4. Build the CLI (Optional)
```bash
cd tools/cli
cargo build --release
./target/release/opspilot status
```

---

## Environment Configuration

Configure `.env.local` inside `apps/web/` for the frontend.
Configure `.env` inside `services/api/` for the backend.

| Variable | Description | Required | Safe to expose? |
| :--- | :--- | :--- | :--- |
| `NEXT_PUBLIC_API_URL` | Rust API URL (e.g. `http://localhost:8000`) | Yes | Yes (Browser) |
| `DATABASE_URL` | PostgreSQL connection string | Yes (Backend) | **NO** |
| `GEMINI_API_KEY` | Key for Google Gemini API | Yes (Backend) | **NO** |

> **Security Note:** Never expose `GEMINI_API_KEY` or `DATABASE_URL` to the frontend client. The frontend strictly communicates with the Rust backend.

---

## Demo Mode

OpsPilot features a deterministic demo mode for hackathons and local validation. The PWA and CLI share the same backend state.

To reset the database to a clean, deterministic seed state:
**Via CLI:**
```bash
cd tools/cli
cargo run -- demo reset
cargo run -- demo
```
**Via PWA:**
Click the `RESET DEMO` button in the operational dashboard.

### Demo Rehearsal Guide
1. **Reset Demo:** Clear state via CLI or PWA.
2. **Report Incident:** Navigate to `/app/incidents/report` and submit a signal.
3. **Show Understanding & Context:** View the structured OKF bundle.
4. **Show Decision & Policy:** Observe the required Supervisor approval.
5. **Execute Task:** Assign the task, switch to Technician view, submit evidence.
6. **Verify:** Use the Supervisor view to approve the evidence.
7. **Show Memory:** View the updated Asset Graph and Operational Memory.
8. **Cross-Check CLI:** Run `opspilot status` to prove the backend is the source of truth.

---

## Security & API Boundary

- **No Frontend AI Access:** The PWA does not possess Gemini credentials.
- **No Direct DB Access:** The PWA relies entirely on REST APIs via `packages/contracts`.
- **Deterministic Authority:** AI outputs are validated by Rust constraints before state changes occur.
- **Auditable Lifecycle:** All actions generate immutable events for the `AuditReplayService`.

*(Demo Limitation: Local dev defaults to permissive CORS. Authentication identities are currently hardcoded mock personas).*

---

## Audit, Replay & Memory

OpsPilot prioritizes institutional memory over ephemeral task completion:
- **Audit:** Immutable lifecycle events linked to specific actors.
- **Replay:** A chronological timeline reconstruction of every incident.
- **Memory:** Verified outcomes are bound to the Asset/Location history.
- **Metrics:** `MTTA`, `MTTR`, open backlogs, and rework rates dynamically calculated. (OpsPilot explicitly surfaces `insufficient_data` when confidence thresholds aren't met).

---

## Testing & Evaluation

The implementation is validated by a rigorous suite:
- **Rust Integration Tests:** 28/28 tests passing (`services/api/tests/`), covering policy, workflow, and verification logic.
- **CLI Checks:** Full command tree verified against the API.
- **Frontend Checks:** TypeScript compiler clean, 0 ESLint errors, zero npm vulnerabilities.
- **Evaluation Fixtures:** Pre-computed context evaluations (`evals/datasets/`).

---

## Current Status & Field Trial Validation

- **Implemented & Validated:** Full Next.js PWA, Rust Core API, CLI Control Plane, Gemini Signal Understanding, Laya Typed Decisioning, OKF Context Engine, Deterministic Policy Engine, Workflow Execution, Offline Sync Engine, Verification Engine, Audit Replay, Operational Memory, Multi-Tenant Isolation, Real Signal Ingestion (Webhooks, Voice, Web, CLI), and Customer Field Trial 1 Validation.
- **Field-Trial Validated:** The closed-loop `Signal → Understand → Context → Decide → Govern → Act → Verify → Outcome → Memory` lifecycle was empirically validated over a 140-signal operational trial. Reduced P50 Time to Triage from 45.0 mins to **4.2 seconds** with 0 false deduplication merges and 26 passing integration tests.
- **Known Limitations:** Production OIDC Identity Provider integration deferred to cloud deployment stage; Email and IoT channels utilize simulated adapter fixtures.

---

## Documentation Map

- [Phase 14 Field Trial Report](docs/implementation/field-trial/final-phase14-report.md)
- [Signal-to-Triage Latency Benchmarks](docs/implementation/field-trial/signal-to-triage-benchmarks.md)
- [Signal Ingestion Architecture](docs/implementation/signal-integrations/signal-ingestion-architecture.md)
- [Phase 13 Ingestion Report](docs/implementation/signal-integrations/final-phase13-report.md)
- [Pilot Readiness Specification](docs/pilot/pilot-readiness.md)
- [Ideal Customer Profile (ICP)](docs/pilot/icp-definition.md)
- [Canonical Pilot Workflow](docs/pilot/canonical-pilot-workflow.md)
- [Metrics Framework & Measurement Model](docs/pilot/metrics-framework.md)
- [Canonical Demo Guide](docs/pilot/demo-guide.md)
- [Pilot Deployment Model](docs/pilot/pilot-deployment-model.md)
- [Phase 12 Productization Report](docs/implementation/productization/final-phase12-report.md)
- [Traceability & Audit](docs/12-traceability.md)

---

## Contributing

We strictly enforce the architectural boundary between the deterministic Rust core and the AI/UI layers. 
- No direct database access from the frontend.
- No bypassing the Policy Engine.
- All new API contracts must be proposed in `packages/contracts/` prior to implementation.

## License

MIT License. See [LICENSE](LICENSE) for details.
