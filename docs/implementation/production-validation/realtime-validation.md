# Realtime SSE Propagation & Reconnection Validation — OpsPilot Phase 11

## Architecture (`services/api/src/http/handlers/stream.rs` & `apps/web/src/lib/useRealtimeStream.ts`)
Realtime updates flow from Axum SSE streams to Next.js PWA clients.

## Validation Scenarios

1. **Live SSE Event Propagation**:
   - `VERIFIED`: Domain events emitted to outbox flush through SSE connection to active PWA clients.

2. **Reconnection & Authoritative Refetch**:
   - `VERIFIED`: Next.js client `useRealtimeStream.ts` triggers an authoritative backend refetch upon network reconnection rather than treating SSE payloads as local state.

3. **Tenant Stream Isolation**:
   - `VERIFIED`: Streams validate `x-organization-id` header; cross-tenant events are excluded.
