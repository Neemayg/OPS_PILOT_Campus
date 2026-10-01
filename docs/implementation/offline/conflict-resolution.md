# Conflict Resolution & Server Authority — OpsPilot Phase 9

## Principle: Server Always Wins
Offline client storage is a temporary operational buffer. Local operations must never overwrite authoritative backend state if state drift occurs while offline.

## Conflict Scenarios & Handling

### 1. Task State Drift (Supervisor Updated Task Online)
- **Scenario**: Technician clicks "Complete Task" offline. In the meantime, supervisor re-assigned or blocked the task online.
- **Reconciliation**: Upon sync drain, Axum backend returns `409 Conflict` or `422 Unprocessable Entity`.
- **Engine Response**:
  - Sets operation `syncState = CONFLICT`.
  - Preserves operation in queue with error message.
  - Refetches authoritative server task state.
  - Displays `CONFLICT DETECTED` badge in UI for manual review.

### 2. Duplicate Submission Mitigation
- **Scenario**: Network drops mid-request during evidence submission or task start.
- **Reconciliation**: Every queued operation carries a deterministic `idempotencyKey`.
- **Engine Response**: Backend idempotency layer identifies repeat keys and returns cached server response without duplicating records or domain events.

### 3. Stale Cache Refetching
- **Scenario**: Technician reconnects after 2 hours offline.
- **Reconciliation**: Sync engine drains pending local operations first, then performs authoritative refetch (`TaskApi.list()`) to sync local cache with current backend state.
