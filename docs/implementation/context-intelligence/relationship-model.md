# OpsPilot Operational Relationship Model

## 1. Domain Relationship Types

OpsPilot enforces a domain-specific graph schema mapping physical and operational dependencies:

| Relationship Type | Source Entity | Target Entity | Meaning |
| :--- | :--- | :--- | :--- |
| `LOCATED_IN` | Asset | Location | Physical location where asset is installed. |
| `PART_OF` | Sub-Location | Parent Location | Spatial inclusion hierarchy (Room 204 in Science Hall). |
| `AFFECTS_ASSET` | Incident | Asset | Incident signal directly impacts asset. |
| `TRIGGERS_TASK` | Decision | Task | Decision generated work task. |
| `ASSIGNED_TO` | Task | User / Team | Operational responsibility assignment. |
| `GOVERNED_BY_POLICY` | Task / Decision | Policy | Regulatory policy governing operation. |
| `REQUIRES_SOP` | Task | SOP | Standard operating procedure required. |
| `PRODUCES_OUTCOME` | Verification | Outcome | Verified operational outcome record. |
