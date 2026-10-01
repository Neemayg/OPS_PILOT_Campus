# OpsPilot Context-Decision Integration Pipeline

## 1. Decision Engine Input Pipeline

Synthesized context flows directly into Laya decisioning and the Policy Engine:

```text
Context Bundle (`incident_contexts`)
                 │
                 ▼
Laya Decision Engine (`evaluate_decision`)
  ├── Evaluates priority, routing, approval necessity
  └── Formulates structured decision proposal
                 │
                 ▼
Deterministic Policy Engine (`evaluate_policy`)
  ├── Validates decision proposal against policy rules
  └── Enforces actor role & scope authority guards
```

---

## 2. Policy Authority Boundary

- Richer context improves decision quality and SOP selection.
- Context does **not** bypass deterministic policy rules or actor authorization boundaries.
