# OpsPilot Ingestion Security Review

## 1. Security Safeguards

| Threat Vector | Mitigation Strategy | Implementation Status |
| :--- | :--- | :--- |
| **Webhook Forgery** | Endpoint validates source secret signatures passed in `x-source-secret` header. | **Verified** |
| **Untrusted Payload Injection** | Ingested text is validated and stored in `incoming_signals` as raw untrusted input. Policy Engine rules govern downstream execution. | **Verified** |
| **Replay Attacks** | Deduplication index on `(source, source_event_id)` rejects duplicate event injection. | **Verified** |
| **Cross-Tenant Contamination** | Ingested signals inherit target location/asset scope boundaries. | **Verified** |
