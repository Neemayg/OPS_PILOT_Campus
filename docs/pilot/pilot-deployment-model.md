# Smallest Pilot Deployment Model — OpsPilot Phase 12

## Deployment Architecture

The pilot deployment architecture uses the existing OpsPilot stack without introducing unnecessary distributed infrastructure:

```
[ Next.js PWA Client ] ──(HTTPS)──> [ Rust Axum Core Pod ] <──(HTTP)── [ Laya Decision Pod ]
                                           │
                                           ├───────> [ SQLite / PostgreSQL DB ]
                                           │
                                           └───────> [ Gemini API (Understand) ]
```

---

## Component Topology

1. **Rust Axum Core Container**: Single Docker container running compiled `opspilot-api` binary on port 8000.
2. **Database**: Managed PostgreSQL database instance (or local persistent SQLite for dev/test pilot).
3. **Next.js PWA Static App**: Served via Node.js runtime or static CDN container.
4. **Laya Service**: Lightweight Python container running typed decision heuristics.

## Explicit Exclusions (No Premature Complexity)
- NO Kafka or RabbitMQ message brokers.
- NO Redis caches or distributed lock servers.
- NO Vector database or specialized graph database.
- NO Kubernetes service mesh or complex ingress controllers.
