# OpsPilot — Two-Founder Synchronization Board

## Current Project Synchronization State

- **Current Shared API Version**: `v1`
- **Current Backend Core**: **RUST CORE (`services/api`) [AUTHORITATIVE]**
- **Current Backend Slice**: **RUST CORE MIGRATION GATE [COMPLETE]**
- **Current Frontend Slice**: Reporter & Supervisor UI APIs Ready; AI Decision Endpoints Available on Rust Core
- **Last Synchronized State**: Rust Core Axum Backend Port & Parity Locked

---

## Log of Contract & Boundary Syncs

### [2026-09-26] Rust Core Migration Gate Complete
- **Owner**: Founder A
- **Changes**: Migrated `services/api` backend from Python/FastAPI to Rust (Axum, Tokio, SQLx). Reproduced all contracts and behaviors for Slices A, B, C, D with 100% parity. Updated Rust CLI (`tools/cli`) to target Rust backend. Recorded ADR-0002.
- **Breaking Changes**: None. Public HTTP API endpoints and JSON request/response contracts remain 100% identical.
- **Python Backend Disposition**: Python API deprecated and moved to `services/api_python_reference/`. Laya service boundary (`services/laya`) remains a Python service on port 8001.
- **Handoff for Founder B**: Founder B's PWA (`apps/web/`) targets `http://localhost:8000` with zero client-side code changes needed.

### [2026-09-26] Slice D — LAYA Operational Decision Engine Complete
- **Owner**: Founder A
- **Changes**: Implemented `POST /api/v1/incidents/{id}/decision` and `GET /api/v1/incidents/{id}/decision`.
