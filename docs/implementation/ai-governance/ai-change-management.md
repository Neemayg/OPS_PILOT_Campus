# OpsPilot AI Change Management & Model Upgrades

## 1. Upgrade Lifecycle

Model versions and prompt changes follow a 4-step governance process:

```text
1. Propose Prompt / Model Change
               │
               ▼
2. Run Offline Evaluation Harness (`evals/datasets/`)
               │
               ▼
3. Compare Model Output vs. Golden Expected Results
               │
               ▼
4. Approve & Update Version Strings (`prompt_version`, `model_version`)
```
