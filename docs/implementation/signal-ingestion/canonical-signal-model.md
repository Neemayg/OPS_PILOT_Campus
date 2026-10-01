# OpsPilot Canonical Signal Model

## 1. Canonical Signal Schema

Every incoming operational signal is represented by a standardized canonical model:

| Field Name | Type | Description |
| :--- | :--- | :--- |
| `id` | String | Unique OpsPilot signal ID (`sig-xxx`). |
| `source` | String | Ingestion channel (`WEBHOOK`, `EMAIL`, `IOT_SENSOR`, `PWA`, `CLI`). |
| `source_event_id` | String | External system event/ticket identifier used for deduplication. |
| `raw_content` | String | Unaltered raw signal text or payload string. |
| `normalized_payload` | Value | Standardized JSON payload containing extracted parameters. |
| `location_id` | Option<String> | Extracted target location identifier. |
| `asset_id` | Option<String> | Extracted target asset identifier. |
| `status` | String | Lifecycle state (`RECEIVED`, `ACCEPTED`, `CORRELATED`, `PROCESSED`, `REJECTED`). |
| `incident_id` | Option<String> | Linked OpsPilot incident ID (`OP-xxxxx`). |
| `received_at` | String | ISO 8601 UTC timestamp of receipt. |
