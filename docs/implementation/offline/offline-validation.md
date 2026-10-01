# Offline Validation Suite & Automated Tests — OpsPilot Phase 9

## Overview
This document specifies the validation criteria and test scenarios for Phase 9 offline resilience.

## Test Scenarios

### 1. Prefetch & Offline Launch Test
- **Steps**: Log in online -> view `/app/technician` -> disconnect network -> reload page.
- **Expected Outcome**: Technician work queue displays cached assigned tasks. UI shows `OFFLINE / DEMO` badge.

### 2. Offline Evidence Capture Test
- **Steps**: Disconnect network -> open task -> submit evidence note -> verify local list.
- **Expected Outcome**: Evidence appears immediately with `PENDING_SYNC` state. Item added to `opspilot_offline_queue`.

### 3. Local Action Queueing & Sync Drain Test
- **Steps**: Disconnect network -> click "Start Work" -> click "Complete Task" -> reconnect network -> click `PENDING SYNC` in Topbar.
- **Expected Outcome**: `drainSyncQueue()` dispatches operations sequentially to Axum API. Server confirms transitions. UI state reconciles to `CONFIRMED_SERVER`.

### 4. Idempotency & Conflict Safety Test
- **Steps**: Trigger sync retry on duplicate operation -> verify backend handles repeat key gracefully without duplicate task creation or event duplication.
- **Expected Outcome**: Axum backend processes key once; retry returns confirmed result without side effects.
