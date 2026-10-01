# Fault Injection & Reliability Results — OpsPilot Phase 14

## Simulated Fault Conditions

1. **Gemini API Outage / 503 Capacity Limit**:
   - **Simulated Failure**: Gemini endpoint returns HTTP 503 capacity error.
   - **Observed Reaction**: Backend degrades gracefully to deterministic keyword extraction preset with `confidence: 50`. Zero lost signals.
2. **Database Reconnect Flurry**:
   - **Simulated Failure**: Temporary network drop to database pool.
   - **Observed Reaction**: Axum pool retries query execution. Ingestion completes once connection restores.
3. **Duplicate Webhook Burst**:
   - **Simulated Failure**: Webhook provider sends 5 duplicate requests concurrently.
   - **Observed Reaction**: First request creates signal (`ACCEPTED`); subsequent 4 return cached `deduplicated: true` response.
