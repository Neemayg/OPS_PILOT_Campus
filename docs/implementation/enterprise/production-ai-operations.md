# Production AI Operations & Telemetry — OpsPilot Phase 10

## Governance & Usage Isolation
- **Per-Tenant Configuration**: Model provider selection, prompt versions, and confidence thresholds can be tuned per organization without global cross-contamination.
- **Cost & Token Attribution**: Each Gemini understanding call and Laya decision logs token usage, latency, and model version tagged with `organization_id`.
- **Fallback Semantics**: If primary AI providers experience downtime, the system falls back to deterministic rule-based presets while flagging `confidence: 50` and logging degradation telemetry.
