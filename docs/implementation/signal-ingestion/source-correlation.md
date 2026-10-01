# OpsPilot Source Correlation Architecture

## 1. Operational Correlation Strategy

Incoming signals are correlated with existing operational incidents based on:
1. **Asset Matching**: Signal refers to the same active `asset_id` currently under repair.
2. **Location Matching**: Signal refers to the same `location_id` within an active incident timeframe window.
3. **External Event Correlation**: Ingestion links `source_event_id` to existing `OP-xxxxx` incident IDs.
