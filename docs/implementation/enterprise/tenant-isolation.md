# Tenant Isolation & Security Boundaries — OpsPilot Phase 10

## Hard Isolation Guarantees
OpsPilot enforces multi-tenant data isolation as a hard security boundary. Organization A cannot view, query, or mutate data belonging to Organization B.

## Multi-Layer Enforcement

1. **Rust Handler Enforcement**:
   Every handler receives `actor: AuthenticatedActor` and passes `actor.organization_id` into SQL query parameters (`WHERE organization_id = ?`).
2. **HTTP Authorization Extractor**:
   Attempts to access resources belonging to a different organization result in HTTP `403 Forbidden` or `404 Not Found` (to prevent identifier enumeration).
3. **Database Query Isolation**:
   SQL queries combine resource ID and organization ID (`SELECT ... WHERE id = ? AND organization_id = ?`).
4. **Realtime SSE Isolation**:
   Server-Sent Event streams filter events by `actor.organization_id` before flushing to the client stream.
5. **Signal Ingestion Scoping**:
   External webhooks and signal adapters must include valid tenant credentials or API keys mapped to an explicit `organization_id`.
