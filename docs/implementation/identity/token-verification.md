# Phase 15 — Token Verification & Authentication Security

## 1. OIDC Token Verification Protocol
The OpsPilot Rust API implements a multi-step token validation process inside `services/api/src/auth.rs`:

```mermaid
graph TD
    Header["Authorization: Bearer <JWT>"] --> Parse["1. Decode Header, Payload & Signature"]
    Parse --> SigVal{"2. HMAC-SHA256 Signature Match?"}
    SigVal -- No --> Err401Sig["HTTP 401: Invalid JWT signature"]
    SigVal -- Yes --> IssVal{"3. Issuer == OIDC_ISSUER?"}
    IssVal -- No --> Err401Iss["HTTP 401: Wrong JWT issuer"]
    IssVal -- Yes --> AudVal{"4. Audience == OIDC_AUDIENCE?"}
    AudVal -- No --> Err401Aud["HTTP 401: Wrong JWT audience"]
    AudVal -- Yes --> ExpVal{"5. Expiration exp > now?"}
    ExpVal -- No --> Err401Exp["HTTP 401: JWT token expired"]
    ExpVal -- Yes --> StatusVal{"6. Active != false & Disabled != true?"}
    StatusVal -- No --> Err403Dis["HTTP 403: User account is disabled"]
    StatusVal -- Yes --> OrgVal{"7. Has org_id claim?"}
    OrgVal -- No --> Err401Org["HTTP 401: Missing organization binding"]
    OrgVal -- Yes --> Actor["Extract AuthenticatedActor (user_id, role, team, org_id)"]
```

## 2. Mandatory Claims Schema
- `sub`: Unique user identifier (e.g. `"usr-prod-100"`)
- `iss`: OIDC issuer URL (e.g. `"https://auth.opspilot.internal/realms/opspilot"`)
- `aud`: OIDC client audience (e.g. `"opspilot-api"`)
- `exp`: Unix timestamp of expiration
- `org_id` / `organization_id`: Customer organization UUID
- `role` / `roles`: User role mapping
- `team`: Department / operational team binding
- `active` / `disabled`: User status flags

## 3. Strict Production Mode Security Policy
When `OPSPILOT_AUTH_MODE=oidc`, unauthenticated requests or requests attempting to use demo headers (`x-actor-role`, `x-organization-id`) without a valid OIDC Bearer token are **REJECTED IMMEDIATELY** with HTTP `401 Unauthorized`. Demo headers are ignored in production.
