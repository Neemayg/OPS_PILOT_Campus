# Offline Gap Analysis — OpsPilot Phase 9

## Overview
This document details the gap analysis conducted prior to implementing Phase 9 connectivity resilience in OpsPilot.

## Evaluated Components & Identified Gaps

### 1. Work Queue & Task Viewing
- **Baseline**: Network-only fetch via `TaskApi.list()`. If offline, fetch threw error and displayed error card.
- **Gap**: Field technicians could not view assigned work once entering dead zones.
- **Resolution**: Implemented client prefetching & fallback local task storage in `localStorage` under `opspilot_cached_tasks`.

### 2. Field Evidence Capture
- **Baseline**: Direct HTTP POST to `/api/v1/tasks/{id}/evidence`.
- **Gap**: Photos/notes captured offline were lost upon page reload or network error.
- **Resolution**: Evidence is stored locally under `opspilot_cached_evidence_prefix_{taskId}` and queued in `opspilot_offline_queue` with idempotency keys.

### 3. Task State Transitions
- **Baseline**: Immediate HTTP POST to `/api/v1/tasks/{id}/start` or `/complete`.
- **Gap**: Client tried to simulate completion as server-verified.
- **Resolution**: Local actions mark task state as `PENDING_SYNC` locally. Final status remains `CONFIRMED_SERVER` only upon Axum backend confirmation.

### 4. Conflict Resolution
- **Baseline**: Client overwrote UI state without checking server revisions.
- **Gap**: Potential silent overwrite if supervisor updated task status online.
- **Resolution**: Server-wins authority rule. 409/422 responses from Axum mark the queued operation as `CONFLICT`, halting auto-overwrite and flagging in Topbar.

### 5. Offline AI & Policy Boundaries
- **Baseline**: AI reasoning and policy evaluations ran in backend handlers.
- **Gap**: Potential risk of attempting client-side AI mock responses or offline policy overrides.
- **Resolution**: AI and Policy remain strictly backend-authoritative. Offline client queues work requests; AI/Policy evaluation executes upon server drain.
