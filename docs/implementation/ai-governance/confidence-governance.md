# OpsPilot Confidence Governance & Thresholds

## 1. Confidence Signal Interpretation

Confidence scores emitted by Gemini and Laya are model signals bounded between `0.0` and `1.0`:

- **High Confidence (`>= 0.90`)**: Automated task creation permitted subject to Policy Engine approval rules.
- **Moderate Confidence (`0.75` to `0.89`)**: Task creation permitted with explicit uncertainty flags attached.
- **Low Confidence (`< 0.75`)**: Forces supervisor approval flag (`requires_approval = true`) and escalates to human review.
