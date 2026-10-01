# OpsPilot Model Contracts & Schema Validation

## 1. Gemini Understanding Contract

| Field Name | Type | Allowed Values / Constraints | Required |
| :--- | :--- | :--- | :---: |
| `summary` | String | Non-empty text summary of raw signal. | Yes |
| `detected_language` | String | Standard language label (e.g. `English`, `Hindi`, `Hinglish`). | Yes |
| `category_candidate` | Option<String> | `HVAC`, `ELECTRICAL`, `PLUMBING`, `FACILITIES`, etc. | No |
| `issue_candidate` | Option<String> | Short issue description string. | No |
| `location_candidate` | Option<CandidateEntity> | Extracted location entity candidate. | No |
| `asset_candidate` | Option<CandidateEntity> | Extracted asset entity candidate. | No |
| `understanding_confidence` | f64 | Bounded `0.0` to `1.0`. | Yes |

---

## 2. Laya Decision Contract

| Field Name | Type | Allowed Values / Constraints | Required |
| :--- | :--- | :--- | :---: |
| `decision_id` | String | Unique decision identifier (`dec-laya-xxx`). | Yes |
| `recommended_priority` | String | `LOW`, `NORMAL`, `HIGH`, `CRITICAL`. | Yes |
| `recommended_routing` | String | Standard team key (`HVAC`, `Electrical`, `Plumbing`, `General_Facilities`). | Yes |
| `requires_approval` | bool | `true` or `false`. | Yes |
| `escalation_level` | String | `NONE`, `SUPERVISOR`, `FACILITIES_MANAGER`, `EMERGENCY_MANAGER`. | Yes |
| `confidence` | f64 | Bounded `0.0` to `1.0`. | Yes |
| `reasoning` | String | Explanatory rationale text. | Yes |

---

## 3. Validation Enforcement

Model outputs are passed through `validate_recommendation_payload`. Unprocessable or out-of-bound values return an `AppError::UnprocessableEntity` error, preventing invalid AI outputs from entering backend state.
