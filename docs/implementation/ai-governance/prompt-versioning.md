# OpsPilot Prompt Versioning Strategy

## 1. Prompt Traceability Standard

Prompts in OpsPilot are treated as version-controlled code artifacts:

- **Gemini Understanding Prompt Version**: `v1.0` (`prompt_version`)
- **Laya Decision Preset Version**: `preset-v1.0` (`preset_version`)
- **Policy Engine Version**: `POL-CAMPUSOPS-v1.0` (`policy_version`)

Every record stored in `incident_understandings` and `incident_decisions` includes the exact prompt/preset version active at execution time.
