# RBAC Permissions Matrix

## 1. Operational Capability Matrix

| Operational Capability | REPORTER | TRIAGE_MANAGER | TECHNICIAN | SUPERVISOR | ADMIN |
|---|:---:|:---:|:---:|:---:|:---:|
| Submit Incident Report | ✅ | ✅ | ✅ | ✅ | ✅ |
| View Own Incident Status | ✅ | ✅ | ✅ | ✅ | ✅ |
| View Dept Triage Queue | ❌ | ✅ | ❌ | ✅ | ✅ |
| Confirm Priority & Category | ❌ | ✅ | ❌ | ✅ | ✅ |
| Assign Technician / Team | ❌ | ✅ | ❌ | ✅ | ✅ |
| View Assigned Task Pack | ❌ | ❌ | ✅ | ✅ | ✅ |
| Accept / Start / Complete Task | ❌ | ❌ | ✅ | ❌ | ✅ |
| Upload Field Evidence | ❌ | ❌ | ✅ | ❌ | ✅ |
| Report Field Deviation | ❌ | ❌ | ✅ | ❌ | ✅ |
| Verify Outcome & Criteria | ❌ | ❌ | ❌ | ✅ | ✅ |
| Approve Incident Closure | ❌ | ❌ | ❌ | ✅ | ✅ |
| Request Rework / Reopen | ❌ | ❌ | ❌ | ✅ | ✅ |
| Manage System Users & Policy | ❌ | ❌ | ❌ | ❌ | ✅ |

## 2. Separation of Duties Invariant
Technicians CANNOT approve their own work verification when separation of duties is active. The backend verifies that the actor performing `POST /api/v1/outcome/:id/approve` holds authority >= `SUPERVISOR` and is distinct from the assigned field technician.
