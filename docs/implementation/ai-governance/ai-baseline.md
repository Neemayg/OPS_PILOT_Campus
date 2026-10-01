# OpsPilot Phase 7 AI Governance Baseline

## 1. Executive Summary

Phase 7 establishes **strict governance, schema validation, prompt versioning, evaluation datasets, and failure semantics** for OpsPilot's AI capabilities.

The core architectural separation remains immutable:
- **Gemini**: Perceptual understanding (signal interpretation, entity candidate extraction, language detection).
- **Laya**: Operational decision recommendations (priority, routing, approval, escalation).
- **Rust Core**: Authoritative governance, context synthesis, policy engine evaluation, task workflow, verification sign-off, and state persistence.

---

## 2. Current AI Architecture Audit

### Gemini Understanding Pipeline (`services/api/src/ai/gemini.rs`)
- Model Identifier: `gemini-3.6-flash` (configurable via `GEMINI_MODEL`).
- Capacity Pool: Round-robin project pool (`GeminiCapacityPool`).
- Output Payload: `GeminiStructuredPayload` (`summary`, `detected_language`, `category_candidate`, `issue_candidate`, `location_candidate`, `asset_candidate`, `confidence`).
- Source Attribution: Tracked in `incident_understandings` table (`model_provider`, `model_version`, `prompt_version`).

### Laya Decision Pipeline (`services/api/src/ai/laya.rs`)
- Microservice / Evaluator: HTTP client calling Laya microservice endpoint or local deterministic evaluator.
- Output Payload: `RecommendationPayload` (`decision_id`, `recommended_priority`, `recommended_routing`, `requires_approval`, `escalation_level`, `confidence`, `reasoning`).
- Source Attribution: Tracked in `incident_decisions` table (`model_provider`, `model_version`, `preset_version`).

---

## 3. Pre-Phase 7 Gaps Addressed

1. **Unmarked Fallback Attribution**: Local fallback outputs were previously recorded with generic model names without distinguishing `execution_mode: "MODEL"` from `execution_mode: "DETERMINISTIC_FALLBACK"`.
2. **Missing Semantic Bounds**: Output validation checked JSON parsing but lacked strict enum validation for priority and routing strings.
3. **Evaluation Dataset Structuring**: Evals datasets needed formal golden expected outputs vs model output comparison.
