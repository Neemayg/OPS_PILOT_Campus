# OpsPilot Domain Event Security Review

## 1. Security Safeguards

| Threat Vector | Mitigation Strategy | Implementation Status |
| :--- | :--- | :--- |
| **Event Forgery** | Event creation restricted to internal Rust workflow services (`log_domain_event_tx`). No public HTTP API exposes direct event creation. | **Verified** |
| **Actor Tampering** | `actor_id` in events derived from database-resolved `UserRow` identity rather than unverified request headers. | **Verified** |
| **Payload Data Exposure** | Events exclude raw authorization headers, credentials, API secrets, and binary file content. | **Verified** |
| **Tamper Resistance** | `domain_events` table is append-only; update queries are restricted to toggling `processed` flags. | **Verified** |
