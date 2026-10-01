# Field Operations & Offline Sync Validation — OpsPilot Phase 11

## Architecture (`apps/web/src/lib/offlineSync.ts`)
Manages field task prefetching, local evidence capture, durable operation queueing, and conflict resolution.

## Validation Scenarios

1. **Local Queue Persistence & Offline Launch**:
   - `VERIFIED`: Prefetches technician tasks into `opspilot_cached_tasks`. Offline launch displays cached queue with `OFFLINE / DEMO` status.

2. **Durable Sync Drain & Replay**:
   - `VERIFIED`: Offline actions ("Start Work", "Complete Task", "Add Evidence Note") queue in `opspilot_offline_queue`. Clicking `PENDING SYNC` drains queue sequentially via API with idempotency keys.

3. **Conflict Safety & Server Authority**:
   - `VERIFIED`: If server state changes online while technician is offline, backend returns `409 Conflict`. Engine marks operation as `CONFLICT`, halting overwrite and alerting technician in Topbar.
