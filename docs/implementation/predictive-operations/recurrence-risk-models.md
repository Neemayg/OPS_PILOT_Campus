# Predictive Operations: Recurrence & Asset Risk Models

## 1. Overview & Architectural Restraint

OpsPilot Phase 16 introduces **Predictive Operations** to transform operational data into proactive intelligence without violating system governance or adding un-governed agent autonomy.

The product principle preserves the exact 9-step operational lifecycle:

```mermaid
graph TD
    A["1. Signal Intake"] --> B["2. AI Understand"]
    B --> C["3. OKF Context Engine"]
    C --> D["4. Laya Decision Engine"]
    D --> E["5. Policy Engine Governance"]
    E --> F["6. Workflow Action"]
    F --> G["7. Verification Engine"]
    G --> H["8. Customer Outcome"]
    H --> I["9. Operational Memory"]
    I -. Proactive Risk Signals & Recurrence .-> C
```

**Key Constraint**: Predictive operations run deterministically over existing relational SQL history and OKF Context Engine structures. No graph databases, vector DBs, or autonomous agents are introduced.

---

## 2. Recurrence Detection Engine

Deterministic recurrence detection scans operational memory for matching entity occurrences across time windows (default: 90 days).

### Recurrence Pattern Schema

| Field | Type | Description |
|---|---|---|
| `pattern_id` | String | Unique pattern identifier (e.g. `rec-asset-AST-HVAC-204`) |
| `pattern_type` | String | Type tag: `same_asset`, `same_location`, `same_subsystem`, `same_type`, `repeat_sla_breach` |
| `entity_id` | String | Primary entity ID (`asset_id` or `location_id`) |
| `recurrence_count` | usize | Total occurrences in observation window |
| `observation_window_days` | u32 | Historical window evaluated (e.g. 90 days) |
| `supporting_incidents` | Vec<String> | Array of exact incident IDs constituting evidence |
| `confidence` | f64 | Strength score calculated as \(0.80 + 0.05 \times \text{count}\) (max 0.98) |
| `category_tag` | String | **`DETERMINISTIC PATTERN`** |

---

## 3. Explainable Asset Risk Model

Every asset risk signal provides a explicit breakdown of reasons ("Why"). Black-box scores are forbidden.

### Explainable Risk Signals

```json
{
  "asset_id": "AST-HVAC-204",
  "asset_name": "AC Unit 204 (Science Bldg)",
  "risk_level": "ELEVATED",
  "risk_score": 75.0,
  "reasons": [
    "4 incidents in 90 days",
    "3 drainage-related issues",
    "repeat repair pattern detected (1 rework)",
    "unresolved open incident present"
  ],
  "incident_count_90d": 4,
  "unresolved_count": 1,
  "repeat_repair_count": 1,
  "category_tag": "DETERMINISTIC PATTERN"
}
```

---

## 4. Operational Hotspots & Zone Clustering

Locations and physical zones where operational issues concentrate are identified by grouping incidents by `location_id`.

- **Block B HVAC Cluster**: `LOC-ROOM-204`
- **Electrical Lab Building**: `LOC-CHEM-102`
- **Plumbing Floor 2**: `LOC-LIB-ELEV-B`

Every hotspot surfaces incident count, time window, trend (`INCREASING` or `STABLE`), and affected asset list.

---

## 5. Proactive SLA Risk Alerting

Proactive SLA risk calculation evaluates open incidents and tasks against target SLA boundaries (e.g. 120 minutes for high priority):

$$\text{Elapsed Ratio} = \frac{\text{Elapsed Minutes}}{\text{Target SLA Minutes}}$$

When elapsed ratio exceeds 40% or approval delays occur:
- Alerts are generated with traceable reason strings: `"Elapsed 85m of 120m target SLA (71%)"`, `"Task pending supervisor approval"`.
- Prevents SLA breaches *before* they occur.

---

## 6. Proactive Recommendation Governance

Recommendations surface proposals such as:
- *"Inspect AC-204 drain line & condensate pump."*
- *"Review recurring HVAC failures in Block B Science Building."*

Every recommendation carries:
1. Reason & Supporting Evidence IDs
2. Model & Prompt Version (`gemini-2.0-flash / opspilot-laya-v1`)
3. Policy Implication (`Requires Supervisor Approval under POL-HVAC-PREVENTIVE-01`)
4. Claim Discipline Tag (`MODEL RECOMMENDATION` or `AI-ASSISTED INTERPRETATION`)

No recommendation mutates state directly—they are proposals until governed through Policy Engine evaluation.
