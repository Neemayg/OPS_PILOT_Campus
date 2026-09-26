# OpsPilot — AI-Native Operational Intelligence & Execution Layer

> **OpsPilot is an AI-native Operational Intelligence & Execution Layer for the Physical World.**

The initial product wedge is **CampusOps**, a proving ground for building an operational memory, context engine, and governed execution framework for physical organizations.

---

## 1. Monorepo Architecture

OpsPilot is structured to allow two founders to develop in parallel cleanly without code ownership overlap or merge friction.

```text
OpsPilot/
├── apps/
│   └── web/                         # PWA & Web Client (Founder B)
├── services/
│   ├── api/                         # FastAPI Modular Monolith (Founder A)
│   └── laya/                        # Laya Operational Decision Engine (Founder A)
├── tools/
│   └── cli/                         # Rust op-pilot CLI (Founder A)
├── packages/
│   ├── contracts/                   # Shared OpenAPI & JSON Schemas (SHARED / PROTECTED)
│   ├── ui/                          # Design System & UI Components (Founder B)
│   └── config/                      # Tooling & Workspace Configs (SHARED)
├── knowledge/                       # Open Knowledge Format (OKF) Specs & Graph Data (Founder A)
├── data/                            # Shared Demo, Seed, & Fixture Data (SHARED)
├── evals/                           # Evaluation Framework & Datasets (Founder A)
├── tests/                           # Integration, E2E, & Contract Tests (SHARED)
├── infra/                           # Docker, DB, & Infrastructure Config (Founder A)
├── scripts/                         # Workspace Dev & Validation Scripts (SHARED)
└── docs/                            # Documentation & Founder Sync Protocols (SHARED)
```

---

## 2. Core Operational Loop

Every workflow in OpsPilot executes through a strictly governed loop:

$$\text{Signal} \longrightarrow \text{Understand} \longrightarrow \text{Context} \longrightarrow \text{Decide} \longrightarrow \text{Govern} \longrightarrow \text{Act} \longrightarrow \text{Verify} \longrightarrow \text{Learn}$$

---

## 3. Two-Founder Development Model

| Component | Owner | Technologies |
| :--- | :--- | :--- |
| **Backend API & Core** | **Founder A** | FastAPI, Python, PostgreSQL, Policy Engine, Audit/Replay |
| **AI Systems** | **Founder A** | Gemini Pool Management, Laya Decision Engine |
| **Knowledge Engine** | **Founder A** | OKF, Operational Graph, Context Engine |
| **CLI** | **Founder A** | Rust (`opspilot`) |
| **Infrastructure & Evals** | **Founder A** | Docker, DB Migrations, Eval Framework |
| **Frontend PWA & Web** | **Founder B** | Next.js, React, Tailwind CSS, PWA |
| **Design System** | **Founder B** | UI Primitives, Component Library |
| **Shared Contracts** | **Shared** | OpenAPI, JSON Schemas (`packages/contracts`) |
| **Demo Data & Docs** | **Shared** | Seed/Demo Datasets, Architecture Documentation |

---

## 4. Architectural Rules & Governance

1. **Backend as Source of Truth**: The PWA and Rust CLI MUST consume the canonical FastAPI backend via `packages/contracts`. Neither interface directly accesses databases or external AI APIs.
2. **AI vs Deterministic Division**: AI handles understanding, contextual extraction, and priority proposals. Deterministic code enforces authentication, policies, state transitions, SLA calculations, and database writes.
3. **Fixed Two-Model AI Architecture**: Gemini performs general multimodal understanding; Laya handles structured operational decision-making. No dynamic LLM routers are permitted.
