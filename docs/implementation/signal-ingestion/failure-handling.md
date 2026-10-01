# OpsPilot Ingestion Failure & Retry Semantics

## 1. Failure Scenarios

| Failure Scenario | Backend Action | Response Code |
| :--- | :--- | :--- |
| **Empty `raw_content`** | Rejects signal with error message | `400 Bad Request` |
| **Empty `source_event_id`** | Rejects signal with error message | `400 Bad Request` |
| **Database Transaction Failure** | Rolls back signal insertion; no incident created | `500 Internal Error` |
| **Duplicate Delivery Retry** | Returns existing canonical signal response (`deduplicated: true`) | `200 OK` |
