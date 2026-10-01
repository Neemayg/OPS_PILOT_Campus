# Enterprise Gap Analysis — OpsPilot Phase 10

## Overview
This document evaluates the architectural gaps between the single-tenant baseline of Phase 9 and the multi-organization enterprise scale standard of Phase 10.

## Identified Gaps & Target Resolutions

| Domain | Phase 9 Baseline | Phase 10 Enterprise Target | Resolution Strategy |
|---|---|---|---|
| **Authentication** | Client-asserted `x-actor-id` or header strings | Authenticated Principal Extractor (`AuthenticatedActor`) | Implement token/header authentication adapter with fallback for local dev & production OIDC compatibility |
| **Multi-Tenancy** | Implicit single organization | Multi-Organization Isolation (`organization_id`) | Add `organizations` entity table & `organization_id` foreign keys to users, incidents, tasks, evidence, audit |
| **Authorization** | Role-based check (Role) | Enterprise RBAC/ABAC (Actor + Role + Org + Team + Scope + Action) | Enforce organization scoping in database queries & Rust policy checks |
| **Cross-Tenant Safety** | Unrestricted access across database | Strict organizational boundary (Org A cannot access Org B) | Enforce `WHERE organization_id = ?` across all handlers; return 403/404 on cross-tenant attempts |
| **Rate Limiting** | Unlimited request execution | Enterprise Rate Limiting & Abuse Protection | Axum middleware with sliding-window / token-bucket rate limiter (429 Too Many Requests) |
| **Readiness Probes** | `/health` check only | Liveness (`/health`) + Readiness (`/api/v1/readiness`) | Implement readiness check validating DB pool status, outbox queue health, storage accessibility |
| **Metrics & Audit** | Global metrics | Organization-scoped metrics & tenant audit replay | Add `organization_id` dimension to metrics & audit event queries |
