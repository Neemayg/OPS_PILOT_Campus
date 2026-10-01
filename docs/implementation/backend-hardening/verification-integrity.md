# OpsPilot Verification & Governance Invariant Protections

## 1. Strict Governance Invariants

OpsPilot enforces three non-negotiable verification invariants:

```text
1. Technician Completion  !=  Verified Outcome
2. AI Evidence Analysis   !=  Final Verification Sign-off
3. Outcome Record         CANNOT exist without a valid Verification ID
```

---

## 2. Invariant Enforcement Details

1. **Technician Completion Boundary**:
   - Marking a task `completed` moves status to `awaiting_verification`. It does **NOT** resolve the underlying incident or create an outcome record.
2. **AI Analysis Containment**:
   - `GeminiEvidenceAnalyzer` provides observation cues and confidence metrics for supervisor decision support. AI output is stored as `evidence_analyses` advisory data and does **NOT** alter verification state directly.
3. **Supervisor Sign-off & Outcome Integrity**:
   - `VerificationWorkflowService::verify_task` requires a valid supervisor actor (`x-actor-authority: SUPERVISOR`).
   - Outcome insertion (`outcomes` table) requires foreign key reference to `verification_id`. An outcome cannot be manufactured independently.
