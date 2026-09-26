# OpsPilot — Founder Code Ownership Specification

## Overview

To enable Founder A and Founder B to build OpsPilot concurrently without merge conflicts or architectural drift, all repository paths are strictly mapped to an owner.

---

## Ownership Matrix

| Repository Directory | Owner | Primary Responsibilities |
| :--- | :--- | :--- |
| `services/api/` | **Founder A** | FastAPI modular monolith (API, domain, workflow, policy, database, audit, AI integration) |
| `services/laya/` | **Founder A** | Laya operational decision engine microservice & model inference |
| `tools/cli/` | **Founder A** | Rust command-line interface (`opspilot`) |
| `knowledge/` | **Founder A** | OKF specifications, entity resolution schemas, operational graph specs |
| `evals/` | **Founder A** | AI evaluation datasets, test cases, metric runners, benchmark reports |
| `infra/` | **Founder A** | Docker configurations, DB migrations, deployment, monitoring setups |
| `apps/web/` | **Founder B** | Next.js PWA (Reporter, Supervisor, Technician, Admin interfaces) |
| `packages/ui/` | **Founder B** | Shared UI component library, design system primitives, tailwind themes |
| `packages/contracts/` | **Shared** | OpenAPI definitions, JSON schemas, generated types |
| `packages/config/` | **Shared** | Tooling configs (ESLint, Prettier, TypeScript, Cargo) |
| `data/` | **Shared** | Canonical demo datasets (`data/demo`), seeds (`data/seed`), fixtures |
| `tests/` | **Shared** | Contract tests, End-to-End integration tests |
| `docs/` | **Shared** | Product specs, architecture blueprints, founder sync logs |
| `scripts/` | **Shared** | Monorepo dev setup, validation, seeding, and execution scripts |

---

## Cross-Boundary Guidelines

1. **Founder A** should NOT modify files under `apps/web/` or `packages/ui/` during feature work.
2. **Founder B** should NOT modify files under `services/`, `tools/cli/`, `knowledge/`, `evals/`, or `infra/`.
3. Changes to **Shared** directories MUST be coordinated via `docs/implementation/founder-sync.md`.
