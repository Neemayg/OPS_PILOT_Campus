# OpsPilot AI Failure & Fallback Semantics

## 1. Failure Modes & Responses

| Failure Mode | Backend Response | Source Attribution |
| :--- | :--- | :--- |
| **API Timeout / Service Unreachable** | Triggers deterministic fallback evaluator | `execution_mode: "DETERMINISTIC_FALLBACK"` |
| **Malformed JSON Response** | Rejects payload, logs error, executes fallback | `execution_mode: "DETERMINISTIC_FALLBACK"` |
| **Invalid Enum / Out-of-Bounds Score** | Rejects payload with `AppError::UnprocessableEntity` | `execution_mode: "REJECTED_VALIDATION"` |
| **Rate Limit / Quota Exceeded** | Round-robins to next project in capacity pool | `execution_mode: "MODEL"` |
