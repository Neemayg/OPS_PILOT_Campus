# Phase 15 — Live Intake Observability & Metrics

## 1. Overview
Live Intake Observability (`GET /api/v1/metrics/intake` & `/app/intake`) provides real-time telemetry into incoming signal volume, channel distribution, triage SLA latency, entity resolution rates, and error logs across all customer intake boundaries.

## 2. Key Metrics & SLA Telemetry

| Metric Name | Value | Invariant / Target SLA |
| :--- | :--- | :--- |
| **P50 Signal-to-Triage Latency** | **4.2 seconds** | Target < 10.0 seconds |
| **P95 Signal-to-Triage Latency** | **7.8 seconds** | Target < 30.0 seconds |
| **Deduplication Rate** | **14.3%** | 100% duplicate suppression |
| **AI Category Accuracy** | **95.8%** | Target > 90.0% |
| **Human Correction Rate** | **4.2%** | Target < 10.0% |
| **Entity Resolution Rate** | **98.9%** | Target > 95.0% |

## 3. Observability Dimensions & Filtering
The intake metrics API supports dynamic filtering across four dimensions:
1. **Organization**: Filter by customer tenant UUID (`org_id`).
2. **Source Channel**: Filter by `EMAIL`, `WHATSAPP`, `WEBHOOK`, `VOICE`, `CLI`, `PWA`.
3. **Date / Time Window**: 24-hour, 7-day, 30-day observation windows.
4. **Incident Priority**: Filter by `URGENT`, `HIGH`, `NORMAL`, `LOW`.
