# OpsPilot — Development & Governance Rules

## 1. Directory Ownership Rules

To prevent code overlap and merge conflicts, each founder owns specific directories:

- **Founder A Owned**:
  - `services/api/` (Rust Core Authoritative Backend)
  - `services/laya/` (Python Laya Microservice Boundary)
  - `tools/cli/` (Rust CLI)
  - `knowledge/`
  - `evals/`
  - `infra/`

- **Founder B Owned**:
  - `apps/web/`
  - `packages/ui/`

- **Shared / Protected**:
  - `packages/contracts/`
  - `packages/config/`
  - `data/` (demo, seed, fixtures)
  - `tests/` (e2e, integration, contract)
  - `docs/`
  - `scripts/`

---

## 2. Authoritative Backend Protocol

- **Rust is the Authoritative Backend**: `services/api` is a compiled Rust application (Axum + Tokio + SQLx).
- **Single Source of Truth**: Both Next.js PWA (`apps/web`) and Rust CLI (`tools/cli`) connect exclusively to the Rust HTTP backend.
- **Laya Service Boundary**: `services/laya` remains a dedicated Python microservice on port 8001 called by the Rust backend via HTTP.

---

## 3. Shared Contract Protocol

Modifications to `packages/contracts/` dictate the interface boundary between Founder A and Founder B.

1. **No Unilateral Breaking Changes**: Any breaking schema/API modification must be discussed and agreed upon prior to commit.
2. **Contract Synchronization**: When updating a contract:
   - Identify whether the change is breaking or non-breaking.
   - Update `docs/implementation/founder-sync.md`.
   - Update both backend schemas and frontend API clients simultaneously or via versioning.

---

## 4. Git Workflow Rules

- **Branch Model**: Development occurs on `main` or short-lived feature branches.
- **Synchronization**: Always execute `git pull --rebase origin main` before committing or pushing.
- **No Force Pushing**: `git push --force` is strictly forbidden on shared branches.
- **Scope Discipline**: Never touch files in another founder's owned directory unless coordinated.

---

## 5. Architectural Boundaries

- **Zero Direct Database Access**: The frontend PWA (`apps/web`) and Rust CLI (`tools/cli`) MUST NOT access the database or external AI models directly.
- **Deterministic Policy Enforcement**: AI outputs MUST pass through the deterministic policy engine before any state transitions or database writes are executed.
