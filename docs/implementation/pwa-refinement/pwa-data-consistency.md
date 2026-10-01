# OpsPilot Cross-Surface Data Consistency Audit

## 1. Traceability Verification (Incident `OP-112484`)

To verify cross-surface data consistency, the canonical incident `OP-112484` was traced across all 8 PWA views and the CLI:

| Surface | Entity ID | Observed State | Backend Field Match |
| :--- | :--- | :--- | :--- |
| **Overview Feed** | `OP-112484` | Status: `RESOLVED` | `incidents.status` = `"resolved"` |
| **Incidents List** | `OP-112484` | Signal: `"AC Unit 204..."` | `incidents.raw_signal` |
| **Incident Detail** | `OP-112484` | Step 9 (`Resolved`) | `stepMap` index = 8 |
| **Understanding** | `OP-112484` | Category: `HVAC` | `incident_understandings.category_candidate` |
| **Context** | `OP-112484` | Location: `LOC-ROOM-204` | `incident_contexts.resolved_entities` |
| **Decision** | `OP-112484` | Priority: `HIGH` | `incident_decisions.recommended_priority` |
| **Policy** | `OP-112484` | Governance: `APPROVED` | `incident_policy_evaluations.result` |
| **Task Queue** | `TSK-5DDE94F2` | Status: `VERIFIED` | `tasks.status` = `"verified"` |
| **Technician** | `TSK-5DDE94F2` | Assignee: `tech-hvac-01` | `tasks.assigned_to` = `"tech-hvac-01"` |
| **Verification** | `VER-112484` | Result: `VERIFIED` | `verifications.result` = `"VERIFIED"` |
| **Graph** | `OP-112484` | Node: `AST-HVAC-204` | Graph edge `AFFECTS_ASSET` |
| **Replay** | `OP-112484` | Events: 4 Audit Events | `audit_events` table count = 4 |
| **CLI Command** | `OP-112484` | `opspilot incident get` | Identical SQLite row output |

---

## 2. Conclusion
All PWA views pull from the same underlying backend SQLite database records. No page displays contradictory or fabricated lifecycle states.
