# Identity & Security Boundaries — OpsPilot Phase 9

## Principles
1. Offline mode MUST NOT grant new authority or alter RBAC roles.
2. Stored offline data MUST remain bounded to the active technician scope.
3. Offline queue execution MUST validate actor identity upon sync drain.

## Boundary Implementation

### 1. Bounded Local Caching
- Caches only tasks explicitly assigned to the logged-in technician (`assigned_to = techId`).
- Prevents downloading full organizational graph, financial, or administrative records.

### 2. Identity Lock on Reconnect
- Every operation in `opspilot_offline_queue` records `actor` context.
- If actor session or identity changes prior to sync drain, pending operations from the prior user are isolated and not submitted under the new actor identity.

### 3. Backend Verification Authority
- Sensitive actions (Supervisor Verification, Outcome Confirmation, Policy Overrides) cannot be authorized offline.
- They remain locked until server connection is established and verified by backend handlers.
