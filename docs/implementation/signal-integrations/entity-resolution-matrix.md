# Intake Entity Resolution Matrix — OpsPilot Phase 13

## Resolution States
Intake-time entity resolution classifies resolved entity matches into three explicit states:

| Resolution State | Condition | Handling |
|---|---|---|
| **`RESOLVED`** | Both `location_id` and `asset_id` unambiguously match database records | Direct binding to context & task creation |
| **`AMBIGUOUS`** | Either `location_id` or `asset_id` matched, but candidate list contains multiple possibilities | Candidate list surfaced to operator UI for confirmation |
| **`UNRESOLVED`** | Neither location nor asset candidates match known DB records | Flagged in UI for manual triage by supervisor |

## Entity Resolution Pipeline (`services/api/src/knowledge/resolver.rs`)
- Maps candidates (`Block B Room 204`, `AC-204`) against canonical OKF entity aliases in real time.
- Prevents silent conversion of uncertain entity guesses into authoritative records.
