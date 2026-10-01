# AI Production Governance & Failure Semantics Validation — OpsPilot Phase 11

## Architecture (`services/api/src/ai/`)
Integrates Gemini (Operational Understanding) and Laya (Typed Decision Engine) with strict failure containment and fallback semantics.

## Tested Scenarios

1. **Schema Validation & Fallback (`test_slice_a_b_c_d_full_flow`)**:
   - `VERIFIED`: Structured responses validate against rigid schemas. When API keys are unconfigured or calls fail, system degrades gracefully to deterministic rule-based presets with `confidence: 50`.

2. **Policy Override Protection**:
   - `VERIFIED`: AI recommendations cannot bypass deterministic policy rules (`test_invariant_7_tier3_action_cannot_become_autonomous`).

3. **Traceability & Versioning**:
   - `VERIFIED`: Every understanding and decision record persists `model_provider`, `model_version`, `prompt_version`, and `confidence`.
