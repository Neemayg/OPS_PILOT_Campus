# Production Performance Baseline & Benchmarks — OpsPilot Phase 11

## Observed Metrics (Local Environment)

- **Environment**: macOS Apple Silicon, Rust 1.85+, Next.js 16 (Turbopack).
- **Compilation Metrics**:
  - `cargo check`: **0.09s** (incremental)
  - `cargo test` (26 test suite cases): **0.44s** total execution time
  - `npm run build` (Next.js PWA): **0.60s** compilation, 13 routes prerendered
- **Runtime Latency (Local Benchmark)**:
  - `/health` Liveness: **< 1ms**
  - `/api/v1/readiness` Readiness: **< 2ms**
  - Incident Creation (`POST /api/v1/incidents`): **~4ms**
  - Policy Evaluation (`POST /policy-evaluation`): **~2ms**

## Scaling Expectations
- `DOCUMENTED ONLY`: Target production capacity per Rust API pod: 2,500 req/sec under PgBouncer connection pooling.
