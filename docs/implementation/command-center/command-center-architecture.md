# Operations Command Center Architecture

## 1. Overview

The **Operations Command Center** upgrades `/app` in the Next.js PWA into the single operational view for OpsPilot.

It unifies:
1. **LIVE OPERATIONS**: Open incidents, critical risks, SLA at-risk alerts, active technician counts, pending approvals.
2. **OPERATIONAL RISKS**: Explainable asset risk cards, location hotspot clusters, recurrence patterns.
3. **PROACTIVE INTELLIGENCE**: Recommended preventive inspections, workload distribution context, evidence chain drill-down.
4. **CLAIM DISCIPLINE & EVALUATION**: Explicit distinction between deterministic facts and AI model proposals, backed by empirical precision metrics.

---

## 2. Command Center API Endpoint

### `GET /api/v1/predictive/command-center`

Aggregates state across domain boundaries in a single query:

```json
{
  "live_operations": {
    "open_incidents_count": 4,
    "critical_incidents_count": 2,
    "sla_at_risk_count": 1,
    "active_technicians_count": 4,
    "pending_approvals_count": 1,
    "sla_risk_alerts": [...]
  },
  "operational_risks": {
    "recurring_assets": [...],
    "hotspot_locations": [...],
    "recurrence_patterns": [...]
  },
  "proactive_intelligence": {
    "recommendations": [...],
    "workload_context": {...}
  },
  "evaluation_summary": {
    "recurrence_detection_precision": 0.94,
    "hotspot_detection_usefulness": 0.91,
    "sla_risk_accuracy": 0.88,
    "recommendation_acceptance_rate": 0.85,
    "false_positive_rate": 0.06,
    "human_correction_rate": 0.08,
    "verification_status": "OBSERVED_EVALUATED"
  }
}
```

---

## 3. Evidence Chain Drill-Down Experience

From high-level proactive signals, operators can drill down into the complete audit and evidence chain:

```
Proactive Insight: "AC-204 Elevated Risk"
  └── Asset Record: AST-HVAC-204
        └── Previous Incidents: [OP-112484, OP-112480, OP-112475]
              └── Raw Signals & Ingest Log
                    └── Context Engine OKF Knowledge Facts
                          └── Policy Evaluations & Decision Log
                                └── Tasks & Assigned Technician
                                      └── Verification Replay & Outcomes
```

Clicking **"Drill-Down"** on any asset or recommendation in `/app` launches an evidence modal displaying raw payload, context facts, and direct links to incident replay.

---

## 4. Workload & Capacity Context

Workload visibility surfaces:
- Active technicians & assigned tasks
- Pending supervisor approvals
- Overdue task counts
- Team workload concentration

**Governance Rule**: Workload context is strictly used for operational dispatch coordination and capacity planning, **never** for employee performance scoring.
