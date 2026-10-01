# OpsPilot Phase 9 Offline Baseline

## 1. Executive Summary

Phase 9 establishes **connectivity-resilient field operations, durable offline synchronization, and server-authoritative conflict safety** across OpsPilot.

Technicians operating in physical field environments (basements, mechanical rooms, remote campus areas) can view assigned work, capture evidence photos/notes, and queue local task progress offline. When connectivity is restored, the local PWA drains its durable sync queue to the Rust backend, reconciling local drafts with authoritative server state.

---

## 2. Core Field Flow Baseline

```text
Technician Online
        │
        ▼
Prefetch Assigned Tasks & Context (`GET /api/v1/tasks?assigned_to=...`)
        │
        ▼
Enter Field Environment (Loss of Connectivity)
        │
        ├── View Cached Task Details & SOP Instructions
        ├── Capture Local Evidence (Photo Base64 / Note text)
        └── Queue Local Progress (`status = PENDING_SYNC`)
        │
        ▼
Restore Connectivity
        │
        ▼
Sync Engine Drains Local Queue to Rust API (`/api/v1/tasks/:id/complete` & `/evidence`)
        │
        ▼
Server Validates & Returns Confirmed Backend State (`status = CONFIRMED_SERVER`)
```

---

## 3. Core Architectural Principle

- **Server Authority Invariant**: Local browser storage is a temporary operational buffer. The Rust backend and SQLite/PostgreSQL database remain the sole authority over domain state, authorization, policy governance, and outcome creation.
