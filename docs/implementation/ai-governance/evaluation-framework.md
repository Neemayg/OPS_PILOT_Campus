# OpsPilot AI Evaluation Framework

## 1. Evaluation Architecture

OpsPilot maintains a dedicated offline evaluation harness under `evals/`:

```text
evals/
├── datasets/                           <-- Golden expectation datasets
│   ├── incident_understanding_eval.json
│   ├── operational_decision_eval.json
│   ├── policy_engine_eval.json
│   ├── context_engine_eval.json
│   ├── verification_eval.json
│   └── workflow_execution_eval.json
└── runners/                            <-- Automated test runners
```

---

## 2. Evaluation Rules

1. **Golden Expectation Protection**: Expected output fixtures are human-reviewed and never updated automatically.
2. **Schema & Semantic Assertions**: Validates json schemas, priority enums, routing vocabulary, and confidence ranges.
3. **CI Reproducibility**: Deterministic evaluation runners test system behavior without requiring live external API credentials.
