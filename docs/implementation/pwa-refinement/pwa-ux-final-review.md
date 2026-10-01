# OpsPilot PWA UX & Interaction Final Review

## 1. Interaction Quality Improvements

1. **Overview Command Center**:
   - Primary focus on **Attention Required** card at top of viewport for high-urgency incidents.
   - Dynamic mode indicator badge (`LIVE BACKEND` vs `DEMO FALLBACK`) in the topbar header.
2. **Incident Ingestion & Media**:
   - Clear distinction between **Voice Dictation** (browser speech recognition dictation into description area) and backend AI understanding.
   - Photo attachment picker with visual thumbnail preview, file size calculation, and removal button.
3. **Task & Technician Experience**:
   - Mobile-first field execution layout on `/app/technician`.
   - Large touch targets for single-tap task status transitions.
4. **Verification Trust Boundary**:
   - Explicit separation between *Technician Completion*, *AI Evidence Analysis*, and *Supervisor Sign-off*.
5. **Operational Graph & Replay**:
   - SVG canvas entity map with relationship badges (`LOCATED_AT`, `AFFECTS_ASSET`, `HOUSES`, `TRIGGERS_TASK`, `ASSIGNED_TO`, `PRODUCES_OUTCOME`).
   - Side drawer inspector answering why created, affected asset, owner, and outcome.
   - Audit trail stream on `/app/incidents/[id]/replay`.
