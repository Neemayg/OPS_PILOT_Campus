# Multi-Organization Tenant Model — OpsPilot Phase 10

## Overview
OpsPilot Phase 10 establishes a strict hierarchical multi-tenant domain hierarchy:

```
Organization (e.g., Demo University, Acme Industrial)
  └── Campus / Site (e.g., Main Campus, Plant A)
        └── Building / Zone (e.g., Block B)
              └── Operational Scope / Assets (e.g., Room 204, AC-204)
                    └── Teams & Users (e.g., HVAC Maintenance)
```

## Relational Schema Isolation

Each organization entity is registered in the `organizations` database table:
- `id`: Unique tenant key (`org-demo`, `org-acme`).
- `name`: Organization name (`Demo University`).
- `status`: Lifecycle status (`active`, `suspended`).
- `created_at`: ISO-8601 timestamp.

## Scoped Entities
1. **Users & Teams**: Belong to a specific `organization_id`.
2. **Incidents & Tasks**: Scoped to the originating organization.
3. **Evidence & Verification**: Restricted to the owner organization.
4. **Audit & Replay**: Audit logs carry `organization_id` to guarantee tenant-isolated historical auditing.
5. **Context & Graph**: Operational graph queries filter nodes and edges by `organization_id`.
