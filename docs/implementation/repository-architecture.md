# OpsPilot — Repository Architecture & Technical Boundaries

## 1. Directory Purpose & Structure

The OpsPilot monorepo is organized to isolate concerns cleanly while serving as a single source of truth:

- `apps/web`: Next.js PWA hosting Reporter, Supervisor, Technician, and Admin user experiences. Owned by **Founder B**.
- `services/api`: FastAPI modular monolith handling API routing, business domain, policy enforcement, Gemini capacity management, OKF context synthesis, audit logging, and persistence. Owned by **Founder A**.
- `services/laya`: Dedicated model inference & decision service for the Laya operational decision engine. Owned by **Founder A**.
- `tools/cli`: Rust CLI binary (`opspilot`) acting as a command-line client over the backend API. Owned by **Founder A**.
- `packages/contracts`: Canonical OpenAPI specifications, JSON schemas, and shared type definitions. **Shared & Protected Boundary**.
- `packages/ui`: Shared design system components and primitives. Owned by **Founder B**.
- `packages/config`: Workspace configuration rules (ESLint, Prettier, TypeScript). **Shared**.
- `knowledge`: Open Knowledge Format (OKF) schema declarations, asset graph structures, and SOP specifications. Owned by **Founder A**.
- `data`: Demo datasets (`data/demo`), seeds, and test fixtures. **Shared**.
- `evals`: Evaluation datasets, metrics, and runners for AI models (Gemini & Laya). Owned by **Founder A**.
- `tests`: End-to-End, contract, and cross-cutting integration test suites. **Shared**.
- `infra`: Containerization, database migrations, and deployment configs. Owned by **Founder A**.
- `scripts`: Environment setup, seed routines, and contract validation scripts. **Shared**.

---

## 2. Dependency Direction & Prohibited Access Patterns

### Allowed Dependency Directions

```text
Founder B (PWA Interface)  ──┐
                             ├──► Shared Contracts (packages/contracts) ──► FastAPI Backend (services/api)
Founder A (Rust CLI)       ──┘
```

### Strictly Prohibited Access Patterns

1. **No Direct Database Access**: PWA (`apps/web`) and Rust CLI (`tools/cli`) MUST NOT connect directly to PostgreSQL or any backend database.
2. **No Direct External AI Calls**: PWA (`apps/web`) MUST NOT call Gemini or Laya APIs directly. All AI interactions are mediated server-side by `services/api`.
3. **No Direct Laya Calls from Frontend**: Laya is accessed exclusively by `services/api` during structured operational decision evaluation.
4. **No LLM Policy Bypass**: AI recommendations (from Gemini or Laya) must pass through deterministic policy validation in `services/api` before executing DB mutations or workflow transitions.

---

## 3. Git Workflow & Conflict Minimization

- Both founders work against `main`.
- Sync workflow before beginning a task:
  ```bash
  git pull --rebase origin main
  ```
- All shared contract edits (`packages/contracts/`) must be recorded in `docs/implementation/founder-sync.md`.
- No force pushes or history rewriting.
