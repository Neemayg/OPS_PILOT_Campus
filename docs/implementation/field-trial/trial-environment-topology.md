# Trial Environment Topology — OpsPilot Phase 14

## Staging Trial Deployment Stack

The 14-day field trial utilizes the minimal production-ready container stack:

```
+------------------+         +-------------------------------+         +-------------------------+
| External Signal  | ------> | Rust Axum Core Container      | ------> | Relational Database     |
| (Webhook / Web)  |         | (opspilot-api:8000)           |         | (PostgreSQL / SQLite)   |
+------------------+         +-------------------------------+         +-------------------------+
                                    │                 │
                                    ▼                 ▼
                             +------------+    +--------------+
                             | Laya Engine|    | Gemini API   |
                             | (Decision) |    | (Understand) |
                             +------------+    +--------------+
```

## Security & Isolation Preservation
1. **Multi-Tenant Scoping**: All trial signals carry `organization_id` (`org-demo` or `org-acme`).
2. **Idempotency Protection**: `source` + `source_event_id` prevents duplicate processing.
3. **Auditability**: Every ingestion pass logs structured records to `audit_events`.
