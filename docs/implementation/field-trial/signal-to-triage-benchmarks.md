# Signal-to-Triage Latency Benchmarks — OpsPilot Phase 14

## Primary Operational Metric: TIME TO TRIAGE

$$\text{Time to Triage} = t(\text{authoritative\_triage\_completed}) - t(\text{signal\_received\_at})$$

## Observed Benchmarks (140 Trial Signals)

| Measurement Stage | Baseline (Manual Triage) | OpsPilot Automated Pipeline | Percentile |
|---|---|---|---|
| **Signal Intake to Incident** | 45.0 mins | **4.2 seconds** | P50 (Median) |
| **P95 Latency** | 90.0 mins | **7.8 seconds** | P95 |
| **P99 Latency** | 180.0 mins | **12.1 seconds** | P99 |

## Breakdown of Latency Components
1. Ingestion & Signature Verification: **12ms**
2. Normalization & Security Scan: **5ms**
3. Gemini Signal Understanding: **3.8s**
4. OKF Entity Resolution & Deduplication: **15ms**
5. Incident Creation & Outbox Dispatch: **18ms**
