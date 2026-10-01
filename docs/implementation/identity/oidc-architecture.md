# Phase 15 — Production OIDC & Keycloak Identity Architecture

## 1. Overview
OpsPilot Phase 15 introduces customer-managed OIDC / Keycloak identity provider integration in the Rust API backend (`services/api/src/auth.rs`). When `OPSPILOT_AUTH_MODE=oidc` is enabled, the backend strictly verifies incoming JWT tokens from `Authorization: Bearer <token>`.

```mermaid
sequenceDiagram
    autonumber
    actor User as Customer Operator / Client
    participant IdP as Keycloak / OIDC Provider
    participant Ingress as API Ingress
    participant API as OpsPilot Rust API
    participant DB as Audit & Domain Event Store

    User->>IdP: Authenticate & Request OIDC Token
    IdP-->>User: Issue Signed JWT (iss, aud, exp, sub, org_id, roles, team)
    User->>Ingress: HTTP Request + Bearer JWT
    Ingress->>API: Route to Axum Extractor (AuthenticatedActor)
    API->>API: 1. Verify HMAC / RSA Signature
    API->>API: 2. Validate Issuer & Audience
    API->>API: 3. Check Expiration (exp > now)
    API->>API: 4. Validate Account Status (disabled != true)
    API->>API: 5. Extract Organization Binding (org_id)
    API->>API: 6. Derive Permissions & Roles
    API-->>User: Authorized Response (200 OK)
    API->>DB: Log Audit Record with Verified Actor ID
```

## 2. Authentication Invariants
1. **Strict Mode Separation**: When `OPSPILOT_AUTH_MODE=oidc`, demo headers (`x-actor-role`, `x-organization-id`) are **STRICTLY REJECTED** (HTTP 401 Unauthorized). There is NO silent fallback to demo defaults in production mode.
2. **Organization Binding**: Every token MUST include a valid `org_id` or `organization_id` claim.
3. **Disabled User Prevention**: Tokens with `disabled: true` or `active: false` return `403 Forbidden`.
4. **Token Verification Test Suite**: 100% of identity verification rules are tested in `tests/production_phase15_tests.rs`.
