# Production Deployment & Environment Architecture — OpsPilot Phase 10

## Environment Separation

OpsPilot supports three distinct deployment tiers:

1. **DEVELOPMENT**:
   - SQLite local file or in-memory DB (`sqlite::memory:`).
   - Local mock adapters for Gemini & Laya.
   - Demo mode auto-seeding enabled (`DEMO_MODE=true`).

2. **STAGING**:
   - PostgreSQL target database.
   - Live Gemini / Laya API connections with staging API keys.
   - Controlled multi-tenant seed data.

3. **PRODUCTION**:
   - Multi-node PostgreSQL with connection pooling (PgBouncer) and read-replicas.
   - Strict secrets management (env / Vault).
   - Distributed S3/GCS blob storage for evidence binaries.
   - Production readiness probes enabled (`/api/v1/readiness`).
