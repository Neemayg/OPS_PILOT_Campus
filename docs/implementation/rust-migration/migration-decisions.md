# Migration Decisions & Trade-Offs

## Architectural Decisions

1. **Framework Choice**: Selected Axum 0.7 + Tokio + SQLx for Rust Core. Axum offers superior performance, native Tokio ecosystem synergy, clean middleware abstractions, and zero-boilerplate routing.
2. **Database Strategy**: Uses SQLx with SQLite (dev/test) and PostgreSQL compatibility (production). Preserves original relational tables (`incidents`, `audit_events`, `incident_understandings`, `incident_contexts`, `incident_decisions`).
3. **Laya Boundary**: The Laya Decision Engine remains a Python service (`services/laya`) on port 8001. The Rust Core integrates with Laya via HTTP using `reqwest`.
4. **Python Reference Material**: Moved the original Python backend codebase to `services/api_python_reference/`.
