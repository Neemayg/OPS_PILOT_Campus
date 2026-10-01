# Signal Intake Observability & Telemetry — OpsPilot Phase 13

## Telemetry Metrics (`/api/v1/metrics/operations`)

1. `signals_received_total`: Total count of incoming operational signals by channel (`Webhook`, `Email`, `Voice`, `IoT`, `PWA`, `CLI`).
2. `signals_deduplicated_total`: Total signals deduplicated on `(source, source_event_id)`.
3. `entity_resolution_rate`: Percentage of signals resolving state `RESOLVED` vs `AMBIGUOUS` vs `UNRESOLVED`.
4. `ai_understanding_latency`: Gemini signal extraction latency (P95/P99).
5. `prompt_injection_attempts`: Total signals flagging security prompt injection markers.
