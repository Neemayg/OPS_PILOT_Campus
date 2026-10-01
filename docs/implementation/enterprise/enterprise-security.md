# Enterprise Security Architecture — OpsPilot Phase 10

## Defense-in-Depth Model

1. **Transport Layer**: Mandatory TLS 1.3 encryption in transit for API, Webhooks, SSE, and DB connections.
2. **Authentication Boundary**: Centralized `AuthenticatedActor` token resolution rejecting unauthenticated payloads.
3. **Multi-Tenant Isolation**: Hard `organization_id` SQL query parameter binding preventing cross-tenant access.
4. **Input Sanitization & Injection Defense**: Parameterized SQL queries via `sqlx` preventing SQL injection; strict payload validation preventing prompt injection.
5. **Least Privilege DB Access**: Rust application connects with non-superuser database privileges.
