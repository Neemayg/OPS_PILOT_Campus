# AI Intake & Structured Signal Understanding — OpsPilot Phase 13

## Role of Gemini Engine
Gemini serves as the `UNDERSTAND` engine during signal intake. It transforms unstructured, multilingual operational text into a structured proposal.

## Extracted Schema (`IncidentUnderstanding`)

```json
{
  "summary": "Water leakage from AC unit in Room 204",
  "category_candidate": "HVAC",
  "issue_candidate": "Water leakage",
  "location_candidate": "Block B / Floor 2 / Room 204",
  "asset_candidate": "AC-204",
  "language": "Hinglish",
  "confidence": 0.94
}
```

## Immutable Boundary Rules
1. **AI Output is Proposal Data**: Gemini outputs are proposals stored in `incident_understandings`.
2. **Authoritative Backend Execution**: Rust backend owns task creation, state transitions, policy authorization, and DB persistence.
3. **Deterministic Fallback**: If Gemini capacity is exhausted or unavailable, backend falls back to rule-based keyword extraction with `confidence: 0.50`.
