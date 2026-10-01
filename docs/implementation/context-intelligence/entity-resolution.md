# OpsPilot Entity Resolution & Ambiguity Management

## 1. Entity Resolution Pipeline

OpsPilot's `EntityResolver` resolves entities from raw text signals and Gemini perception outputs into candidate entities:

```text
Input Text Signal ("Room 204 AC Unit leaking water")
                        │
                        ▼
            `EntityResolver::resolve_with_ambiguity`
                        │
       ┌────────────────┼────────────────┐
       ▼                ▼                ▼
   RESOLVED         AMBIGUOUS        UNRESOLVED
  Single Match     Multiple Matches  Zero Matches
  (Conf >= 0.95)   (List candidates) (Explicit gap)
```

---

## 2. Match Types & Confidence Ratings

| Match Type | Description | Confidence Score |
| :--- | :--- | :--- |
| `direct_id` | Match by exact primary entity ID lookup (`ast-ac-204`). | `0.98` |
| `location_constrained` | Match by alias filtered by location constraint (`Room 204`). | `0.98` |
| `exact` | Match by exact name string. | `0.95` |
| `alias` | Match by secondary alias phrase. | `0.88` |

---

## 3. Ambiguity & Uncertainty Representation

When multiple candidate entities match (e.g. `ast-ac-204-a` and `ast-ac-204-b`), resolution returns `ResolutionResult::Ambiguous` with explicit candidates rather than picking arbitrarily.
