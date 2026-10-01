# OpsPilot Temporal Context & Recurrence Reasoning

## 1. Temporal Ordering & Timeline Construction

Operational context is ordered along a temporal continuum:

```text
Historical Records (Past Outcomes & Audits)
                   │
                   ▼
Current Operational State (Active Tasks & Evidence)
                   │
                   ▼
Future / Planned Actions (Policy Recommendations)
```

---

## 2. Recurrence Detection Rules

The context engine detects operational recurrence when:
- Multiple past incidents refer to the same `asset_id` or `location_id`.
- The issues occurred within a defined operational lookback window (e.g. 90 days).
- Surfaces recurrence warning alerts to Laya decisioning and the PWA operator view.
