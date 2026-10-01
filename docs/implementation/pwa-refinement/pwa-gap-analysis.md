# OpsPilot PWA Gap Analysis & Refinement Requirements

## 1. Identified Root Causes & Technical Gaps

### Gap 1: Fresh Database Initialization (0 Data)
- **Problem**: When a new backend container spins up (e.g. on Render), SQLite database tables were created empty (`0` incidents).
- **Resolution**: Implemented automatic database seeding in `init_db` (`services/api/src/db/mod.rs`). If `SELECT COUNT(*) FROM incidents` is 0 on startup, the backend automatically runs `seed_canonical_data` to seed canonical operational datasets.

### Gap 2: KPI Metrics Display
- **Problem**: The Overview Dashboard needed clear visual distinction between measured 0 values, active counts, and `insufficient_data` states.
- **Resolution**: Ensured `MetricsApi.getOperations()` response values are mapped directly without client-side fake calculations.

### Gap 3: Incident Signal Ingestion & Photo Attachment
- **Problem**: Incident reporting page needed photo attachment preview, attachment removal/replacement, and Zod form validation.
- **Resolution**: Enhanced `/app/incidents/report` to include photo file picker, preview card, and direct persistence into backend incident creation.

### Gap 4: Technician Work Queue & Execution Flow
- **Problem**: Technician page (`/app/technician`) needed robust task handling for `tech-hvac-01` and error boundary resilience.
- **Resolution**: Verified task query mappings, ensured status badge rendering matches task state machine (`ASSIGNED`, `IN_PROGRESS`, `COMPLETED`, `VERIFIED`), and provided clean loading/empty states.

### Gap 5: Operational Graph Reliability
- **Problem**: Graph page (`/app/graph`) needed null-safe edge & node mapping to prevent rendering exceptions when switching incident selections or when nodes are sparse.
- **Resolution**: Added safe null-checking for node anchors, entity context resolution, and side drawer detail inspector.

---

## 2. Architectural Verification Guidelines

1. **No Client-Side Business Authority**: All workflow state transitions (`ASSIGNED` -> `IN_PROGRESS` -> `COMPLETED` -> `VERIFIED`) are executed on the Rust server via Axum endpoints.
2. **Explicit Fallback Mode Indicator**: If backend network fetch fails, fallback mode displays a clear warning badge so the user knows local demo fixtures are active.
3. **Cross-Interface Consistency**: Any incident reported in the PWA is immediately visible in `opspilot incident list` CLI command.
