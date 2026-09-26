# OpsPilot — Stage 0: Engineering Foundation & Architecture Freeze

## 1. Executive Purpose

This document formally freezes the engineering foundation for **OpsPilot** (wedge: **CampusOps**) for **Stage 0**. Stage 0 establishes a production-grade, modular monolith backend foundation, micro-boundary AI decision service, canonical knowledge schema, shared API contract boundary, and Rust CLI tool—ensuring both Founder A and Founder B can develop in parallel safely without architectural ambiguity.

---

## 2. Current Repository State

The repository is a clean monorepo configured with clear founder boundaries:
- **Git Remote**: `https://github.com/Neemayg/OPS_PILOT_Campus.git` (`main`)
- **Initial Setup**: Architecture, founder code ownership matrices, and directory boundaries established.

---

## 3. Ratified Technology Stack & Versions

| Layer | Ratified Technology | Version / Specification | Rationale |
| :--- | :--- | :--- | :--- |
| **Backend API** | Python + FastAPI | Python 3.13+, FastAPI 0.115+ | High performance, async support, native Pydantic v2 schemas. |
| **Database** | PostgreSQL + `pgvector` | PostgreSQL 16+ | Relational domain model + native vector storage for semantic retrieval. |
| **ORM / Migration** | SQLAlchemy 2.0+ + Alembic | SQLAlchemy 2.0.35+ | Async ORM session management and versioned DB schema migrations. |
| **AI (General)** | Google Gemini API | Gemini Flash / Pro (2026 Pool API) | Speech, vision, structured extraction, synthesis. Managed via server-side capacity pool. |
| **AI (Operational)** | Laya Service | Python / FastAPI microservice | Dedicated service boundary for typed operational decisions (priority, routing, escalation). |
| **Knowledge Spec** | Open Knowledge Format (OKF) | OKF v1 Schema | Canonical representation for campus assets, SOPs, policies, and locations. |
| **CLI Client** | Rust | Rust 1.98+ (`clap`, `tokio`, `reqwest`, `serde`) | High-performance, zero-dependency binary interface for operator execution. |
| **Frontend PWA** | Next.js + React | Next.js 14+ (TypeScript) | Reserved for Founder B workstream. |

---

## 4. Founder Ownership & Boundary Boundaries

```text
       Founder B                      Founder A
    ┌─────────────┐                ┌─────────────┐
    │  apps/web/  │                │ services/api│
    │ packages/ui │                │services/laya│
    └──────┬──────┘                │ tools/cli/  │
           │                       │  knowledge/ │
           │                       │   evals/    │
           │                       │   infra/    │
           │                       └──────┬──────┘
           ▼                              ▼
    ┌────────────────────────────────────────────┐
    │    SHARED: packages/contracts/ (OpenAPI)   │
    └────────────────────────────────────────────┘
```

- **Founder A Owned**: `services/api/`, `services/laya/`, `tools/cli/`, `knowledge/`, `evals/`, `infra/`
- **Founder B Owned**: `apps/web/`, `packages/ui/`
- **Shared Contracts & Specs**: `packages/contracts/`, `packages/config/`, `data/`, `tests/`, `docs/`, `scripts/`

---

## 5. Architectural Contracts & Security Boundaries

1. **Strict Client-to-Backend Layering**:
   $$\text{PWA Client / Rust CLI} \xrightarrow{\text{packages/contracts}} \text{FastAPI Backend (\texttt{services/api})} \xrightarrow{} \text{PostgreSQL / AI Services}$$
2. **Deterministic Policy Control**:
   - AI outputs (Gemini & Laya) are *proposals only*.
   - Database mutations, authorization, state transitions, and SLA enforcement MUST pass through the deterministic policy engine in `services/api`.
3. **Gemini Server-Side Capacity Pool**:
   - Up to 10 Gemini credentials configured server-side.
   - Round-robin selection with error fallback, rate-limit tracking, and project telemetry.
   - Keys are NEVER exposed to `apps/web`.

---

## 6. Definition of Done (Stage 0 Checklist)

- [x] Technology decisions documented & ratified.
- [x] Repository structure established with clean git anchors.
- [x] `services/api` modular monolith foundation configured (FastAPI, Pydantic v2, SQLAlchemy async engine, CORS, health endpoint).
- [x] `services/laya` decision engine service boundary initialized (`/health` and typed decision schemas).
- [x] Gemini `GeminiCapacityPool` implemented with round-robin balancing and telemetry.
- [x] `knowledge/okf` schema and sample OKF validator created.
- [x] Shared `packages/contracts` populated with OpenAPI v1 spec and JSON schemas.
- [x] Rust CLI (`tools/cli`) initialized, compiling, and supporting `opspilot status` backend health checks.
- [x] Tests passing across backend (`pytest`) and CLI (`cargo test`).
- [x] No application features (Incident Core, RAG, Laya fine-tuning) prematurely implemented.

---

## 7. Next Engineering Slice

**SLICE A — INCIDENT CORE**
