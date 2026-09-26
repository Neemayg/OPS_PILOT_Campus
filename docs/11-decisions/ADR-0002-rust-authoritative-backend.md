# ADR-0002: Rust Core as Authoritative Monolithic Backend

## Status
Accepted

## Context
OpsPilot requires a fast, low-overhead, memory-safe, unified operational core to handle real-world signals, execute deterministic state transitions, synthesize operational context, query AI models (Gemini & Laya), and log audit trails.

The prototype backend for Slices A–D was initially built in Python (FastAPI). However, having separate language backends or maintaining dual implementations creates technical drift, contract divergence, and operational overhead.

## Decision
1. **Rust is the Authoritative OpsPilot Backend**: The application backend inside `services/api/` is implemented in Rust using Axum, Tokio, and SQLx.
2. **Clients**: Both Next.js PWA (`apps/web/`) and the Rust CLI (`tools/cli/`) connect exclusively to the Rust HTTP backend.
3. **Laya Service Exception**: `services/laya/` remains an isolated Python service boundary running Laya typed decision models on port 8001, accessed by the Rust backend via HTTP.
4. **Python Backend Disposition**: The Python prototype implementation inside `services/api/` is deprecated and preserved under `services/api_python_reference/` for reference only.

## Consequences
- Single compiled binary backend for operational execution.
- High concurrency and low latency for HTTP routing, OKF entity resolution, and context assembly.
- All client apps share identical OpenAPI and JSON Schema contracts enforced by the Rust core.
