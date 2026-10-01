# Rate Limiting & Abuse Protection — OpsPilot Phase 10

## Rate Limiting Architecture
OpsPilot protects public-facing API endpoints, webhooks, and expensive AI inference triggers against resource exhaustion and denial-of-service attempts.

## Quotas & Thresholds

| Endpoint Family | Rate Limit Quota | Strategy | Rejection Response |
|---|---|---|---|
| **Incident Creation (`/api/v1/incidents`)** | 60 req / min per Org | Token Bucket | `429 Too Many Requests` |
| **Webhook Ingestion (`/api/v1/ingest/webhook`)** | 300 req / min per Source | Sliding Window | `429 Too Many Requests` |
| **AI Inference (`/understand`, `/decision`)** | 30 req / min per Org | Fixed Window | `429 Too Many Requests` |
| **PWA / General Queries** | 600 req / min per Client | Token Bucket | `429 Too Many Requests` |
