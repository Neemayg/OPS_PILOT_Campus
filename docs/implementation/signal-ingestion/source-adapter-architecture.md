# OpsPilot Source Adapter Architecture

## 1. Adapter Abstraction

All external operational channels connect to OpsPilot via canonical source adapters:

```text
External Source          Adapter Transform                 Canonical Signal Store
(Webhook / Sensor /      (Normalize headers,               (`incoming_signals` table)
 Email / PWA / CLI)       parse JSON, extract IDs)
         │                         │                                  │
         └─────────────────────────┼──────────────────────────────────┘
                                   │
                                   ▼
                       OpsPilot Incident (`OP-xxxxx`)
```

---

## 2. Supported Source Types

1. `PWA`: Human operator reports via Next.js web application.
2. `CLI`: Operator commands via Rust command-line tool.
3. `WEBHOOK`: Automated HTTP webhooks from external ticketing systems (Jira, ServiceNow, PagerDuty).
4. `EMAIL`: Inbound support emails converted to structured signal payloads.
5. `IOT_SENSOR`: Building automation systems, temperature sensors, leak detectors.
