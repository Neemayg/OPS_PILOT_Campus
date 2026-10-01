# OpsPilot AI Observability & Telemetry

## 1. Structured Logging Fields

Every AI execution emits structured tracing events:

```json
{
  "timestamp": "2026-10-01T19:00:00Z",
  "event": "ai_invocation",
  "provider": "google",
  "model": "gemini-3.6-flash",
  "prompt_version": "v1.0",
  "project_id": "opspilot-core-prod-01",
  "execution_mode": "MODEL",
  "confidence": 0.94,
  "duration_ms": 245
}
```

---

## 2. Cost & Latency Metrics

- Latency recorded per model invocation (`duration_ms`).
- Invocation counts and fallback frequencies tracked in operational metrics.
