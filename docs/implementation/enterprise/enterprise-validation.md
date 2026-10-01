# Enterprise Validation Suite & Security Matrix — OpsPilot Phase 10

## Security Test Matrix

### 1. Cross-Tenant Incident Access Test
- **Action**: Authenticated user in `org-demo` requests `/api/v1/incidents/OP-9999` belonging to `org-acme`.
- **Expected Outcome**: HTTP `403 Forbidden` or `404 Not Found`. Cross-tenant data leak prevented.

### 2. Cross-Tenant Task & Evidence Isolation Test
- **Action**: User in `org-acme` attempts to view evidence `/api/v1/evidence/EV-204` belonging to `org-demo`.
- **Expected Outcome**: Access denied deterministically by Rust backend query filtering (`WHERE organization_id = 'org-acme'`).

### 3. Readiness Probe Verification Test
- **Action**: Issue GET `/api/v1/readiness`.
- **Expected Outcome**: Returns HTTP 200 with JSON payload `{"status":"ready","checks":{"database":"connected","outbox":"healthy","storage":"accessible"}}`.
