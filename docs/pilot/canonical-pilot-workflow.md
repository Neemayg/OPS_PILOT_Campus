# Canonical Pilot Workflow — OpsPilot Phase 12

## Closed-Loop Operational Lifecycle

The canonical pilot workflow demonstrates the complete 9-stage closed loop for physical operations:

```
[1. Signal] ──> [2. Understand] ──> [3. Context] ──> [4. Decide] ──> [5. Govern]
                                                                        │
[9. Memory] <── [8. Outcome]    <── [7. Verify]  <── [6. Act] <─────────┘
```

---

## Step-by-Step Pilot Walkthrough

### 1. Signal Intake (Multimodal / Hinglish)
- **Input**: Multilingual raw report: *"Block B Floor 2 Room 204 ka AC-204 water leak ho raha hai paani carpet par gir raha hai"*.
- **Source**: Reporter Aisha Khan (REP-1) via Web Signal Ingestion / PWA.

### 2. AI Understanding (Gemini Engine)
- **Extracted Structure**:
  - `Location`: Block B $\cdot$ Floor 2 $\cdot$ Room 204 (`LOC-204`)
  - `Asset`: Split AC (`AC-204`)
  - `Issue`: Active water leakage onto carpet
  - `Category`: HVAC
  - `Confidence`: High (92%)

### 3. Context Reconstruction (OKF & Graph Engine)
- **Context Assembly**:
  - **Asset History**: 2 prior drainage leak incidents on `AC-204` in the past 60 days.
  - **SOP Procedure**: *"Inspect indoor unit and drain line; isolate electrical power if water approaches outlets."*
  - **Occupancy Context**: Occupied lecture room.

### 4. Typed Operational Decision (Laya Engine)
- **Typed Recommendation**:
  - `Priority`: P1 (High)
  - `Routing`: HVAC Maintenance Team (`TEAM-HVAC`)
  - `Recommended Assignee`: Dave Miller (`tech-hvac-01`)
  - `Approval Required`: True (Occupied room water risk policy rule)

### 5. Policy Governance (Deterministic Policy Engine)
- **Policy Evaluation**:
  - Rule Matched: *"Occupied-room water leakage requires immediate supervisor approval."*
  - Result: Action `AUTO_EXECUTE` BLOCKED; `SUPERVISOR_APPROVAL` MANDATED.
  - SLA Constraint: 2-Hour Resolution SLA set.

### 6. Controlled Task Execution (Technician Field PWA)
- **Action**: Task `TSK-2048` created in `PENDING_APPROVAL`.
- **Approval**: Supervisor Priya Sharma approves task via PWA/CLI.
- **Field Work**: Technician Dave Miller opens task, starts work, captures photo & note evidence offline (`PENDING_SYNC`).
- **Sync**: Upon reconnect, OpsPilot Sync Engine drains queue and confirms evidence upload.

### 7. Evidence Verification (Verification Engine)
- **Submission**: Evidence photo and technician repair note uploaded.
- **Evaluation**: Supervisor reviews repair note against checklist. Result: `VERIFIED`.

### 8. Operational Outcome (Outcome Engine)
- **Record**: `RESOLVED` outcome recorded. Resolution duration logged.
- **Relational Binding**: Outcome permanently bound to `AC-204` and `LOC-204`.

### 9. Institutional Memory (OKF & Graph Update)
- **Memory Update**: `AC-204` asset history appended with verified resolution.
- **Recurrence Tracking**: Recurrence counter updated to 3 incidents; flags asset for preventive drain line replacement during next maintenance cycle.
