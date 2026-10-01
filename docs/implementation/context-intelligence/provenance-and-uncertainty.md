# OpsPilot Provenance & Uncertainty Management

## 1. Provenance Attestation

Every fact in the synthesized `incident_contexts` bundle includes explicit provenance:

| Provenance Label | Origin Source |
| :--- | :--- |
| `OKF_REGISTRY` | Static Knowledge Base Dictionaries / Files. |
| `DATABASE_HISTORY` | Relational SQLite / PostgreSQL table records (`incidents`, `outcomes`). |
| `GEMINI_PERCEPTION` | Real-time AI understanding extraction payload. |
| `OPERATIONAL_MEMORY` | Historical outcome memory store. |

---

## 2. Explicit Uncertainty Representation

Uncertainty is explicitly surfaced in the context payload under `uncertainties`:
- `["Location unconfirmed", "Asset candidate ambiguous"]`
- Ambiguous entity candidates are presented with candidate IDs and confidence scores so operators can inspect choices without silent system guessing.
