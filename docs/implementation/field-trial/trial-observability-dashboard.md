# Trial Observability Dashboard Specification — OpsPilot Phase 14

## PWA Intake Journey View (`/app/incidents/report` & `/app/incidents`)

Operators can visually inspect every stage of the intake journey:

```
RAW SIGNAL ──> NORMALIZED SIGNAL ──> AI UNDERSTANDING ──> RESOLUTION ──> INCIDENT ──> TRIAGE
```

## Dashboard Telemetry Metrics
1. **Signal Volume by Channel**: Webhook (50), Web (40), Voice (25), CLI (15), Email/IoT (10).
2. **Signal-to-Triage Latency**: P50 4.2s, P95 7.8s, P99 12.1s.
3. **Deduplication Rate**: 14.3% (20 duplicates prevented).
4. **Resolution State Distribution**: `RESOLVED` (85%), `AMBIGUOUS` (10%), `UNRESOLVED` (5%).
5. **AI Fallback Frequency**: 1.4% (2 capacity drops).
