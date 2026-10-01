# Human-in-the-Loop Feedback & Correction Analysis — OpsPilot Phase 14

## Human Review Workflow

During the 14-day field trial, operators reviewed AI signal proposals in the PWA Incident Triage view.

## Observed Corrections

- **Total Signals Reviewed**: 120
- **Operator Corrections**: **7 Signals (5.8% Correction Rate)**
- **Correction Breakdown**:
  - 4 Location corrections (e.g. "Science Block" clarified to "Block B").
  - 2 Priority adjustments (P2 adjusted to P1 due to occupied room carpet risk).
  - 1 Asset ID correction (`AC-204` vs `AC-205`).

## Audit Integrity
Operator corrections preserve the original Gemini proposal in `incident_understandings` while updating authoritative incident attributes.
