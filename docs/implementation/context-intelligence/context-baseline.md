# OpsPilot Phase 6 Context Baseline

## 1. Executive Summary

Phase 6 evolves OpsPilot's context engine from static string retrieval toward a **coherent, provenance-aware, temporal operational situation model**.

The resulting context bundle feeds into Laya decisioning while keeping all operational authority and policy governance strictly in the backend.

---

## 2. Context Engine Architecture Baseline

```text
Raw Incident Signal + Gemini Understanding Payload
                    │
                    ▼
          OKF Knowledge Registry (`KnowledgeRegistry`)
                    │
                    ▼
          Entity Resolver (`EntityResolver`)
  ├── Target Entity Lookup (Direct ID, Exact Name, Alias)
  ├── Match Type (exact, alias, location_constrained)
  └── Confidence Rating (0.0 to 1.0)
                    │
                    ▼
          Context Builder (`ContextBuilder`)
  ├── Resolved Entities & Candidates
  ├── Operational Relationships (`LOCATED_IN`, `PART_OF`, `AFFECTS`)
  ├── Relevant Facts & Maintenance History
  ├── Applicable SOPs & Policies
  ├── Responsible Team & Personnel
  └── Explicit Uncertainties & Conflicts
                    │
                    ▼
          Persisted `incident_contexts` Record in DB
```

---

## 3. Pre-Phase 6 Limitations Identified

1. **Static Fallback Overrides**: Previously relied on hardcoded fallback JSON blocks for sample incident scenarios when resolution returned empty.
2. **Binary Resolution State**: Lacked explicit representation for `AMBIGUOUS` entities (e.g. multiple candidate AC units in building).
3. **Disconnected Relational History**: Did not query real database tables (`outcomes`, `tasks`, `verifications`) for past incident history on the target asset/location.
