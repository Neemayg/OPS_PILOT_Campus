# Production Deployment Validation — OpsPilot Phase 11

## Deployment Artifacts & Status

1. **Rust Axum Core Backend (`services/api`)**:
   - `VERIFIED`: Builds binary target clean (`cargo build --release`). Statelessly configurable via environment variables (`PORT`, `DATABASE_URL`, `GEMINI_API_KEY`, etc.).

2. **Next.js PWA Client (`apps/web`)**:
   - `VERIFIED`: Production bundle compiles cleanly via `npm run build` with PWA manifest (`manifest.webmanifest`).

3. **Rust CLI Tool (`cli`)**:
   - `VERIFIED`: CLI binary interacts with API endpoints using identical `AuthenticatedActor` identity parameters.

4. **Multi-Region Cloud Deployment**:
   - `NOT YET VERIFIED`: Deployment to Kubernetes / AWS ECS cloud environment deferred to production rollout stage.
