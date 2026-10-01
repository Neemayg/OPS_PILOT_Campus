# Sync Engine Architecture — OpsPilot Phase 9

## Architecture Diagram
```
+---------------------+     +-----------------------+     +------------------------+
|  Field Operations   | --> | Local Queue Store     | --> | Network Reachability   |
| (Start/Complete/Ev) |     | (opspilot_off_queue)  |     | (GET /health)          |
+---------------------+     +-----------------------+     +------------------------+
                                                                      |
                                                                  (Online)
                                                                      v
+---------------------+     +-----------------------+     +------------------------+
| Server Confirmation | <-- | Replay Operations     | <-- | Drain Engine           |
| (Axum DB Update)    |     | (with IdempotencyKey) |     | (drainSyncQueue)       |
+---------------------+     +-----------------------+     +------------------------+
```

## Core Components (`apps/web/src/lib/offlineSync.ts`)

1. **Queue Store (`opspilot_offline_queue`)**:
   - Stores `OfflineOperation` objects sequentially.
   - Operations include `id`, `type`, `targetEntityId`, `payload`, `idempotencyKey`, `retryCount`, and `syncState`.

2. **Reachability Checking (`checkBackendReachability`)**:
   - Performs HTTP GET `/health` with a 3-second timeout.
   - Distinguishes physical network connection from actual Rust API reachability.

3. **Causal Ordering & Replay**:
   - Replays operations in creation-time order (`START_TASK` -> `SUBMIT_EVIDENCE` -> `COMPLETE_TASK`).
   - Ensures dependent operations are not dispatched out of order.

4. **Status Notification Event**:
   - Emits `opspilot:sync_status` window event whenever queue state updates.
   - Topbar updates reactive counters (`PENDING SYNC`, `SYNCING...`, `CONFLICT DETECTED`).
