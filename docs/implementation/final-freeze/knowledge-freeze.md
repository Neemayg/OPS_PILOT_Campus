# OpsPilot — Operational Knowledge (OKF) Freeze Specification

## Status: FROZEN

This document locks the knowledge representation and entity resolution subsystem.

---

## 1. Knowledge Structure (`knowledge/okf/`)
- **Canonical Format**: Operational Knowledge Format (OKF v1.0.0).
- **Knowledge Components**:
  - `locations.json`: Physical layout (Campus, Buildings, Floors, Rooms, spatial constraints).
  - `assets.json`: Equipment inventory (HVAC, Electrical, Plumbing, IDs, locations).
  - `procedures.json`: SOP checklists, safety requirements, required roles.
  - `policies.json`: Governing rules, risk tiers, authority requirements.
  - `people.json`: Staff directory, roles (`STUDENT`, `TECHNICIAN`, `SUPERVISOR`), skills.

---

## 2. Deterministic Context Assembly
- **`ContextBuilder`**: Resolves alias entity mentions (e.g. "Science Hall 204" → `LOC-ROOM-204`), maps relevant SOP procedures, checks recurrence, and attaches missing information flags.
- **Provenance & Traceability**: Every context bundle records `context_version` and `knowledge_version` (`OKF-CAMPUSOPS-v1.0.0`).
- **Zero Hallucination Guarantee**: Entities not present in OKF registry are flagged as `uncertainties` rather than hallucinated by AI.
