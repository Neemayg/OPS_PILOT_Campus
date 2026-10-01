# OpsPilot PWA Realtime Integration

## 1. PWA Realtime Hook Architecture

The Next.js PWA consumes realtime events via `useRealtimeStream` (`apps/web/src/lib/useRealtimeStream.ts`):

```typescript
// React Hook Usage in PWA Components
const { isConnected, lastEvent } = useRealtimeStream(user.id);

useEffect(() => {
  const handleDomainEvent = (e: CustomEvent<DomainStreamEvent>) => {
    const evt = e.detail;
    if (evt.aggregate_type === "TASK" || evt.aggregate_type === "VERIFICATION") {
      // Trigger authoritative refetch of task list or incident detail
      refetchActiveTasks();
    }
  };

  window.addEventListener("opspilot:domain_event", handleDomainEvent as EventListener);
  return () => window.removeEventListener("opspilot:domain_event", handleDomainEvent as EventListener);
}, []);
```

---

## 2. Updated Operational Surfaces

- **Supervisor Verification Queue**: Automatically updates when technician submits completed work.
- **Technician Task List**: Instantly reflects newly assigned tasks.
- **Incident Lifecycle Views**: Transitions incident status badges automatically upon policy evaluation and verification sign-off.
