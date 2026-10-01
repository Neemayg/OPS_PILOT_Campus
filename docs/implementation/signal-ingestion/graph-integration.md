# OpsPilot Ingested Signal Graph Integration

## 1. Source Entity Nodes in Operational Graph

External signals enrich the operational relationship graph:

```text
 (Source: WEBHOOK) ─── GENERATED ───► (Signal: sig-8f2a1b9c)
                                            │
                                            ▼ INSTANTIATED
                                    (Incident: OP-849201)
                                            │
                                            ▼ AFFECTS
                                    (Asset: ast-ac-204)
```

Operators can trace from external webhook ticket IDs directly to graph relationships and verified outcomes.
