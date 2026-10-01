# Multi-Instance Safety & Coordination — OpsPilot Phase 10

## Distributed Safety Guarantees
- **No In-Memory Singletons**: Stateful operations rely on PostgreSQL transaction locks rather than local Node/Rust memory singletons.
- **Idempotent Background Jobs**: Signal ingestion and outbox processing use atomic state updates (`UPDATE incoming_signals SET status = 'PROCESSING' WHERE status = 'PENDING'`) to ensure single-execution semantics across multiple backend instances.
