# Production Observability & Tracing — OpsPilot Phase 10

## Tracing & Structured Logging
- **Framework**: `tracing` and `tracing-subscriber` in Rust Axum core.
- **Layers**: `TraceLayer::new_for_http()` provides per-request HTTP latency, status code, and method logging.
- **Correlation IDs**: `x-request-id` and `correlation_id` are propagated through handlers, domain event creation, audit logging, and SSE broadcasts.

## Health & Readiness Probes
- `/health`: Liveness probe for load balancer health checks. Returns HTTP 200 OK.
- `/api/v1/readiness`: Readiness probe testing DB connectivity (`SELECT 1`), outbox queue status, and storage accessibility before routing traffic.
