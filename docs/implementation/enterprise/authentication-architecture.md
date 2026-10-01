# Authentication Architecture — OpsPilot Phase 10

## Overview
Phase 10 replaces client-asserted identity headers with an enterprise authentication boundary (`AuthenticatedActor`) implemented in the Rust Axum backend.

## Architectural Flow
```
+------------------+         +----------------------------+         +---------------------------+
| PWA / CLI Client | ------> | Bearer Token / Org Header  | ------> | Axum AuthenticatedActor   |
| (Session / OIDC) |         | (Authorization / x-org-id) |         | (FromRequestParts)        |
+------------------+         +----------------------------+         +---------------------------+
                                                                                  |
                                                                                  v
                                                                    +---------------------------+
                                                                    | Scope & Permission Context|
                                                                    | (Org, Role, Team, Scope)  |
                                                                    +---------------------------+
```

## Extractors & Header Processing (`src/auth.rs`)

1. `x-organization-id`: Identifies the target organization tenant context (`org-demo`, `org-acme`, `org-globex`). Defaults to `org-demo` for backward compatibility.
2. `Authorization: Bearer <token>` / `x-actor-id`: Extracted to verify principal identity.
3. `AuthenticatedActor` Context:
   - `user_id`: Unique identifier of authenticated principal.
   - `name`: Display name.
   - `role`: Role assignment (`Supervisor`, `Technician`, `Admin`).
   - `team`: Assigned operational team (`HVAC Maintenance`, `Electrical`).
   - `organization_id`: Explicit organization boundary.
   - `scope`: Operational scope (`Block B`).
   - `permissions`: Fine-grained permission set (`incident:read`, `task:write`, etc.).

## OIDC & IdP Provider Compatibility
The `AuthenticatedActor` trait design allows swapping internal bearer validation for standard OIDC IdP token verification (such as Keycloak, Auth0, Microsoft Entra ID, or Okta) without altering downstream handler or policy logic.
