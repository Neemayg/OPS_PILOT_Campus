# Rust Core Architecture & Framework Selection

## 1. Overview

The authoritative OpsPilot backend is implemented as a single, compiled, high-performance Rust web application residing in `services/api/`. It serves both the Next.js PWA frontend (`apps/web/`) and the Rust CLI client (`tools/cli/`).

---

## 2. Web Framework & Async Runtime Selection (ADR Summary)

- **HTTP Framework**: **Axum 0.7** (built on top of `tokio`, `hyper`, and `tower`). Axum provides type-safe routing, seamless Serde integration, modular middleware via Tower, and high async concurrency.
- **Async Runtime**: **Tokio 1.x**.
- **Database Access**: **SQLx 0.8** with PostgreSQL and SQLite support (for zero-dependency local dev/test).
- **Serialization / Deserialization**: **Serde** + `serde_json`.
- **HTTP Client**: **Reqwest** (with connection pooling and async support for Gemini API and Laya service calls).
- **Error Handling**: Custom domain errors implementing `axum::response::IntoResponse` with standardized JSON error payloads.

---

## 3. Directory Layout & Module Boundaries

```text
services/api/
├── Cargo.toml
└── src/
    ├── main.rs                 # Binary entry point & CLI flag parsing
    ├── config/                 # Environment variables & runtime settings
    ├── db/                     # SQLx database connection pool & migrations
    ├── domain/                 # Core domain types (Incident, Audit, Understanding, Context, Decision)
    ├── http/                   # Axum HTTP routes, handlers, middleware & schemas
    │   ├── handlers/
    │   ├── middleware/
    │   └── schemas/
    ├── ai/                     # AI integrations (Gemini API capacity pool & Laya HTTP client)
    │   ├── gemini.rs
    │   └── laya.rs
    ├── knowledge/              # OKF Knowledge Registry, Entity Resolver & Context Engine
    │   ├── okf.rs
    │   ├── resolver.rs
    │   └── context_builder.rs
    ├── audit/                  # Audit event logging helper
    └── errors/                 # Standardized application & HTTP error definitions
```

---

## 4. Key Architectural Guarantees

1. **Single Authoritative Backend**: All database mutations, state transitions, AI calls, entity resolutions, and audit event logs pass strictly through this Rust core.
2. **Deterministic Governance**: AI model outputs (Gemini & Laya) are treated as unconfirmed proposals.
3. **API Contract Compatibility**: Strictly satisfies `packages/contracts/openapi/openapi.yaml` and `packages/contracts/json-schema/`.
