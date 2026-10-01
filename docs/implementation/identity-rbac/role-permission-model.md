# OpsPilot Role & Permission Model

## 1. Operational Roles

OpsPilot defines 6 operational roles mapped to operational capabilities:

| Role | Role Code | Primary Responsibilities |
| :--- | :--- | :--- |
| **Reporter** | `REPORTER` | Submit incidents, view incident status, inspect reported outcomes. |
| **Technician** | `TECHNICIAN` | Claim assigned tasks, upload evidence, transition tasks to completed. |
| **Supervisor** | `SUPERVISOR` | Assign tasks, evaluate verification requirements, approve verification, request rework. |
| **Facilities Manager** | `FACILITIES_MANAGER` | Oversee team routing, approve high-risk policy actions, inspect metrics & graph. |
| **Emergency Manager** | `EMERGENCY_MANAGER` | Handle Tier-3 emergency incidents and policy overrides. |
| **System** | `SYSTEM` | Automated understanding, decisioning, and policy evaluation actors. |

---

## 2. Permission Matrix

| Operation / Action | REPORTER | TECHNICIAN | SUPERVISOR | FACILITIES_MANAGER |
| :--- | :---: | :---: | :---: | :---: |
| `incidents:create` | ✅ | ✅ | ✅ | ✅ |
| `incidents:read` | ✅ | ✅ | ✅ | ✅ |
| `task:start` | ❌ | ✅ | ✅ | ✅ |
| `task:complete` | ❌ | ✅ | ✅ | ✅ |
| `evidence:upload` | ❌ | ✅ | ✅ | ✅ |
| `task:assign` | ❌ | ❌ | ✅ | ✅ |
| `verification:approve` | ❌ | ❌ | ✅ | ✅ |
| `verification:rework` | ❌ | ❌ | ✅ | ✅ |
| `metrics:inspect` | ❌ | ✅ | ✅ | ✅ |
| `audit:replay` | ✅ | ✅ | ✅ | ✅ |
