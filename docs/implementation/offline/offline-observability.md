# Offline Observability & Metrics — OpsPilot Phase 9

## Telemetry & Event Tracking

The Sync Engine (`offlineSync.ts`) tracks key sync metrics:

1. `queued_operation_count`: Total operations currently in `opspilot_offline_queue`.
2. `pending_evidence_count`: Number of offline evidence items awaiting backend upload.
3. `sync_attempts_count`: Total sync drain executions triggered.
4. `sync_success_count`: Successfully synced operations verified by Axum.
5. `sync_conflict_count`: Server conflict count (409/422 responses).
6. `sync_failure_count`: Retried network/server error count.

## Reactivity & DOM Events
- Window event `opspilot:sync_status` dispatches updated metrics to UI components.
- Topbar and Technician views subscribe to provide real-time visual feedback without manual page refreshes.
