# OpsPilot Realtime Stream Authorization & Scoping

## 1. Actor Authentication & Connection Scoping

Realtime connections to `/api/v1/stream` are authenticated and scoped using backend identity resolution:

```text
SSE Request Header (`x-actor-id`)
             │
             ▼
UserService::resolve_actor(&pool, actor_id)
             │
             ▼
Database Identity Verification (`users` table)
  ├── Extract Role (`REPORTER`, `TECHNICIAN`, `SUPERVISOR`, `FACILITIES_MANAGER`)
  ├── Extract Team (`HVAC`, `Electrical`, `Plumbing`, `Facilities Operations`)
  └── Extract Scope (`Science Complex`, `Main Campus`)
             │
             ▼
Authoritative Event Stream Filtering
```

---

## 2. Security Boundaries

- **Client Authority Isolation**: Clients cannot subscribe to arbitrary raw database streams.
- **Backend Enforced Filtering**: Event dispatching verifies event relevance against actor team/scope before payload transmission.
- **Zero Credentials Exposure**: No internal database credentials, API tokens, or secrets are transmitted in SSE streams.
