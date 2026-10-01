# OpsPilot Graph API & PWA Integration

## 1. Graph Endpoints

OpsPilot exposes bounded REST endpoints for operational graph inspection:

- `GET /api/v1/incidents/:id/context`: Returns synthesized operational context bundle.
- `GET /api/v1/memory/asset/:id`: Returns asset historical timeline.
- `GET /api/v1/memory/location/:id`: Returns location historical timeline.
- `GET /api/v1/memory/recurrence/:incident_id`: Returns recurrence analysis.

---

## 2. PWA Graph View Capabilities

- Interactive operational node graph visualizer under `/app/graph`.
- Nodes represent Incidents, Locations, Assets, Tasks, Technicians, SOPs, and Outcomes.
- Clicking nodes filters related operational context and navigates to backend resources.
