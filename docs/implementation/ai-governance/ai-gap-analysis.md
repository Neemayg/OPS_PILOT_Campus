# OpsPilot AI Governance Gap Analysis

## 1. Identified AI Governance Gaps

| Area | Baseline State | Phase 7 Governed Target State |
| :--- | :--- | :--- |
| **Execution Mode Traceability** | Undifferentiated model vs fallback source labels | Explicit `execution_mode` metadata (`MODEL` vs `DETERMINISTIC_FALLBACK`) stored on every understanding & decision record |
| **Semantic Validation** | JSON parsing validation only | Strict validation for priority enums (`LOW`, `NORMAL`, `HIGH`, `CRITICAL`), routing vocabulary, and confidence range (`0.0`–`1.0`) |
| **Prompt & Model Versioning** | Hardcoded or environment string | Centralized prompt versioning (`v1.0`) and traceable model identifiers in all AI records |
| **Evaluation Datasets** | Basic JSON fixtures | Structured golden evaluation datasets in `evals/datasets/` comparing expected vs actual model outputs |
| **Prompt Injection Protection** | Untrusted raw input passed to prompts | Input sanitization + Policy Engine isolation guarantees user signal text cannot override policy rules |

---

## 2. Invariant Governance Rule

AI models produce proposals. Backend Policy Engine rules and supervisor verification retain 100% of domain authority.
