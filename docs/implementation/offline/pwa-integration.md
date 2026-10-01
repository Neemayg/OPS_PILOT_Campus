# PWA Integration & Field User Experience — OpsPilot Phase 9

## UI State Badging Hierarchy

| State Badging Label | Visual Indicator | Meaning |
|---|---|---|
| `LIVE BACKEND` | Green Pill + Pulse Dot | Connected to live Axum backend |
| `DEMO / OFFLINE` | Amber Pill | Operating in standalone or offline fallback mode |
| `PENDING SYNC (N)` | Blue Pill (Interactive) | N operations stored locally waiting for reconnect |
| `SYNCING...` | Blue Pill + Ping Dot | Sync drain engine currently replaying operations |
| `CONFLICT DETECTED` | Red Pill | Server rejected a local state mutation due to state drift |
| `CONFIRMED_SERVER` | Green Text / Badge | Verified and persisted by authoritative Rust backend |

## Field Workflow Integration
1. **Technician Work Queue (`/app/technician`)**:
   - Prefetches assigned tasks on load.
   - Falls back to `getCachedTasks()` when network is unavailable.
2. **Task Detail View (`/app/tasks/[id]`)**:
   - Allows capturing evidence notes offline.
   - Queues "Start Work" and "Complete Task" transitions.
   - Merges local evidence with server evidence.
