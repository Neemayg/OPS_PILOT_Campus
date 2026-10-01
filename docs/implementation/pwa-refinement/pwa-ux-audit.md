# OpsPilot Screen-by-Screen UX Audit

## 1. Overview Dashboard (`/app`)
- **Visual Hierarchy**: Attention Required (active incidents needing immediate action) -> Operational KPIs -> Recent Incidents -> Metrics Summary.
- **KPI Handling**: Supports `0` (measured zero), `insufficient_data` (yellow notice), and backend error banners.

## 2. Incident Reporting (`/app/incidents/report`)
- **Signal Input**: Large structured textarea for raw operational signal.
- **Media**: Camera/file upload picker with image preview, file size metadata, and removal option.
- **Voice Dictation**: Web Speech Recognition API with real-time transcript streaming and audio dictation notice.

## 3. Incident Lifecycle Detail (`/app/incidents/[id]`)
- **Lifecycle Stepper**: Visual progress tracker through 9 stage steps (`Signal` -> `Understanding` -> `Context` -> `Decision` -> `Policy` -> `Assigned` -> `In Progress` -> `Verification` -> `Resolved`).
- **AI Explainability**: Human-readable Gemini understanding summary, OKF context bundle, Laya decision rationale, and policy rule trace.

## 4. Technician Mobile Work Queue (`/app/technician`)
- **Mobile First**: Optimized touch targets, clear badge indicators (`ASSIGNED`, `IN_PROGRESS`, `COMPLETED`), and single-tap task navigation.
- **Field Action Flow**: Task start, instructions review, evidence photo capture, and completion dispatch.

## 5. Verification & Governance (`/app/incidents/[id]/verification`)
- **Trust Boundary**: Visual separation between Technician Completion, AI Evidence Analysis, and Final Supervisor Sign-off.
- **Actionable Rework**: Explicit Rework request drawer for missing evidence or incomplete tasks.

## 6. Operational Graph (`/app/graph`)
- **SVG Canvas**: Multi-node rendering (`Incident`, `Location`, `Asset`, `Task`, `Person`, `Outcome`) with relationship labels (`LOCATED_AT`, `AFFECTS_ASSET`, `HOUSES`, `TRIGGERS_TASK`, `ASSIGNED_TO`, `PRODUCES_OUTCOME`).
- **Side Drawer**: Node property inspector with entity detail navigation.

## 7. Replay Audit Log (`/app/incidents/[id]/replay`)
- **Audit Stream**: Chronological audit timeline rendering event types (`SIGNAL_INGESTED`, `GEMINI_UNDERSTANDING`, `OKF_CONTEXT_ASSEMBLED`, `LAYA_DECISION_GENERATED`, `TASK_VERIFIED`).
