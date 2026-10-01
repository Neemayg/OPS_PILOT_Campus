# Enterprise Architecture Baseline — OpsPilot Phase 10

## Executive Summary
OpsPilot has successfully established an integrated platform incorporating Rust Core execution, Next.js PWA, Rust CLI, OKF/context intelligence, deterministic policy, Gemini understanding, Laya decisioning, domain events, SSE, and offline field operations. Phase 10 focuses on enterprise scale, real authentication, multi-organization tenancy, tenant isolation, production operations, observability, rate limiting, and disaster recovery.

## Current Platform Baseline Assessment

### 1. Identity & Actor Model
- **Current State**: Handlers accept `x-actor-id` header or payload actor names (e.g. `tech-hvac-01`, `Ravi Kumar`, `Priya Sharma`).
- **Baseline Behavior**: Roles, teams, and scopes exist in the `users` table, but authentication verification is not enforced by a centralized trusted token or OAuth/OIDC principal adapter.

### 2. Organizational Tenancy
- **Current State**: Single operational domain (`Demo University`, `Block B`, `Room 204`).
- **Baseline Behavior**: Entities (`incidents`, `tasks`, `audit_events`, `evidence`) do not include explicit `organization_id` column boundaries.

### 3. API & Middleware Security
- **Current State**: Axum router exposes standard CORS and tracing layers.
- **Baseline Behavior**: Authorization is checked per handler. Lacks global rate-limiting middleware, multi-tenant query scope enforcement, and explicit `/readiness` probe.

### 4. Database & Persistence Architecture
- **Current State**: Versioned relational migrations supporting SQLite and PostgreSQL target.
- **Baseline Behavior**: Foreign keys link `incidents` and `tasks`. Lacks explicit row-level organization isolation keys or tenant filtering indexes.

### 5. Production Observability & Telemetry
- **Current State**: `tracing::info!` macros, structured audit logs, SSE event streaming.
- **Baseline Behavior**: Lacks correlation IDs across micro-operations, per-organization metrics aggregation, and explicit health/readiness separation.
