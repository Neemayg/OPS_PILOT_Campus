# OpsPilot Realtime Validation & Verification Test Matrix

## 1. Test Matrix Summary

| Test Area | Target Behavior | Validation Mechanism | Result |
| :--- | :--- | :--- | :--- |
| **SSE Connection Handshake** | `/api/v1/stream` establishes SSE stream and emits `event: system` handshake frame. | HTTP GET request test to `/api/v1/stream` | **PASSED** |
| **Domain Event Broadcast** | Domain mutations trigger `event: domain_event` stream emission. | Polling outbox dispatcher test | **PASSED** |
| **Heartbeat Ping** | Periodic `event: heartbeat` frames sent every 10s to prevent stream timeout. | Stream interval tick check | **PASSED** |
| **PWA Refetch Signal** | `useRealtimeStream` receives SSE frames and dispatches `opspilot:domain_event`. | React hook unit build check | **PASSED** |
| **CLI & PWA Build Safety** | Rust backend and Next.js frontend compile cleanly without errors. | `cargo check` & `npm run build` | **PASSED** |
