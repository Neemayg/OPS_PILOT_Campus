# Secrets Management — OpsPilot Phase 10

## Security Principles
1. Zero secrets in source control or Git history.
2. Zero secrets exposed to client-side Next.js PWA code.
3. Strict environment variable abstraction in `services/api/src/config.rs`.

## Managed Secrets
- `DATABASE_URL`: Connection string for SQLite/PostgreSQL.
- `GEMINI_API_KEY`: API credentials for Gemini Operational Understanding.
- `LAYA_API_KEY`: Credentials for Laya Typed Decisioning.
- `OBJECT_STORAGE_SECRET`: Secret key for object storage evidence uploads.
- `WEBHOOK_SIGNING_SECRET`: HMAC key for verifying external webhook payloads.
- `JWT_SIGNING_KEY`: Key for validating enterprise bearer tokens.
