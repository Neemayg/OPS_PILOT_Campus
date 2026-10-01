# Enterprise Authorization Architecture — OpsPilot Phase 10

## Policy Evaluation Tuple
Authorization in OpsPilot evaluates an 8-tuple rule engine:

$$\text{Evaluate}(\text{Actor}, \text{Role}, \text{Organization}, \text{Team}, \text{Scope}, \text{Resource}, \text{Action}, \text{PolicyVersion})$$

## Deterministic Governance
- **No Client-Side Authority**: Authorization decisions are evaluated deterministically in the Rust Policy Engine.
- **Supervisor Verification**: Protected actions such as final incident resolution or task verification require explicit `Supervisor` or `Admin` role authority within the matching `organization_id`.
- **RBAC & ABAC Synergy**: Combines Role-Based Access Control (RBAC) for coarse actions with Attribute-Based Access Control (ABAC) for location/asset scope evaluation.
