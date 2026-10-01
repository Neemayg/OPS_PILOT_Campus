# Normalization Engine Architecture — OpsPilot Phase 13

## Normalization Pipeline Stage

Before an incoming signal is evaluated by Gemini or resolved against the OKF entity database, it undergoes a deterministic normalization pass:

```
[ Raw Signal Payload ] ──> [ Trim Whitespace & Sanitization ] ──> [ Metadata Structuring ] ──> [ Canonical Normalized Payload ]
```

## Normalization Tasks

1. **Whitespace & Encoding Standardization**:
   - Strips leading/trailing whitespace and normalizes Unicode line endings.
2. **Raw Content Preservation**:
   - Preserves exact raw string in `raw_content` column for audit compliance.
3. **Structured Payload Assembly**:
   - Wraps content in JSON structure: `{"source": "...", "source_event_id": "...", "content": "...", "metadata": {...}}`.
4. **Security Analysis & Injection Sanitization**:
   - Scans text for prompt injection keywords (`ignore previous instructions`, `grant admin privileges`) and flags `security_analysis.prompt_injection_attempt`.
