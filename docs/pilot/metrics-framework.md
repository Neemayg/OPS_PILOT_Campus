# Pilot Measurement Model & Metrics Architecture — OpsPilot Phase 12

## Metrics Framework Overview

OpsPilot establishes a strict 4-tier measurement framework. Every metric has an explicit source of truth, measurement point, time window, aggregation method, and interpretation boundary.

---

## 1. System Metrics

| Metric | Source of Truth | Measurement Point | Window | Aggregation | Interpretation Boundary |
|---|---|---|---|---|---|
| **API Response Latency** | Rust Axum Middleware | HTTP Request Finish | 5-min sliding | P95 / P99 | Measures server processing time (excludes client network) |
| **Outbox Event Latency** | `domain_events` table | Created vs Processed | 1-hour | Average (ms) | Measures event queue processing health |
| **SSE Stream Health** | `stream_events` handler | Ping interval / Disconnect | Real-time | Active count | Tracks active SSE connections per tenant |

---

## 2. Workflow Metrics

| Metric | Source of Truth | Measurement Point | Window | Aggregation | Interpretation Boundary |
|---|---|---|---|---|---|
| **Time to Triage (MTTT)** | `incidents` table | Reported $\rightarrow$ Understood | Daily | Median (mins) | Measures AI understanding speed |
| **Time to Assign (MTTA)** | `tasks` table | Created $\rightarrow$ Assigned | Daily | Median (mins) | Measures supervisor routing latency |
| **Time to Resolution (MTTR)**| `outcomes` table | Reported $\rightarrow$ Verified | Weekly | Median (hrs) | Measures total closed-loop resolution time |
| **SLA Adherence Rate %** | `policy_evaluations` | SLA Deadline vs Outcome | Weekly | Percentage % | Tracks percentage of tasks completed within policy SLA |

---

## 3. Customer Outcome Metrics

| Metric | Source of Truth | Measurement Point | Window | Aggregation | Interpretation Boundary |
|---|---|---|---|---|---|
| **Duplicate Signal Reduction**| `incoming_signals` | Deduplication Key Match | Monthly | Total Count | Measures signals deduplicated before ticket creation |
| **Repeat Incident Frequency**| `incident_contexts` | Recurrence Query | Monthly | Percentage % | Measures repeat breakdowns on identical assets |
| **Unverified Closure Rate** | `verifications` table | Task Done vs Verified | Weekly | Percentage % | Tracks tasks closed without verified evidence |

---

## 4. AI Quality Metrics

| Metric | Source of Truth | Measurement Point | Window | Aggregation | Interpretation Boundary |
|---|---|---|---|---|---|
| **Extraction Accuracy %** | `incident_understandings`| Correct Entity Match | Weekly | Percentage % | Percentage of correct asset/location extractions |
| **Recommendation Acceptance**| `incident_decisions` | Laya Decision vs Action | Weekly | Percentage % | Rate at which supervisor accepts Laya routing |
| **AI Fallback Frequency** | AI Capacity Pool | Fallback Trigger Event | Daily | Count | Frequency of fallback to rule-based presets |
