# OpsPilot Model Versioning & Provider Configuration

## 1. Centralized Model Identifiers

Model versions are configured via environment variables and stored in database records:

- `GEMINI_MODEL`: Defaults to `gemini-3.6-flash`.
- `LAYA_SERVICE_URL`: Target microservice endpoint.

All AI response payloads and relational database records store:
- `model_provider`: `google` (Gemini) or `laya` (Laya).
- `model_version`: Active model identifier string.
- `execution_mode`: `MODEL` or `DETERMINISTIC_FALLBACK`.
