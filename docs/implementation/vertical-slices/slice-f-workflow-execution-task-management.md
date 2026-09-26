# Slice F: Workflow Execution & Task Management

## Purpose
Slice F represents the transition of OpsPilot from governance (`GOVERN`) to execution (`ACT`). It takes a valid policy evaluation produced by the deterministic Policy Engine and, only when permitted, creates and executes the corresponding internal operational workflow (`Task` / `Work Order`).

The Task acts as the bridge between AI/policy recommendations and real-world technician execution while enforcing deterministic boundaries and server-side authority.

---

## Architecture & Flow
```
INCIDENT (Signal)
  ↓
GEMINI (Understand)
  ↓
OKF CONTEXT ENGINE (Know)
  ↓
LAYA (Decide)
  ↓
POLICY ENGINE (Govern)
  ↓
WORKFLOW AUTHORIZATION CHECK
  ↓
TASK CREATION / APPROVAL / ASSIGNMENT / EXECUTION (Act)
```

---

## Task Domain Model
The `Task` object preserves full backward traceability:
- `id`: Unique task identifier (`TSK-XXXXXXXX`)
- `incident_id`: Linked Incident ID
- `policy_evaluation_id`: Linked Policy Evaluation ID
- `decision_id`: Linked Laya Decision ID
- `context_id`: Linked Operational Context ID
- `title`: Task summary/title
- `description`: Detailed task instructions and context
- `assigned_to`: Assigned technician ID
- `assigned_by`: Assigning supervisor or system ID
- `required_role`: Role required for technician assignment (e.g. `HVAC_TECHNICIAN`)
- `status`: Canonical workflow state
- `created_at` / `updated_at` / `started_at` / `completed_at`: Microsecond ISO timestamps
- `approvals`: Audit history of explicit human approvals
- `notifications`: History of internal notification events

---

## Canonical Task State Machine
```
[CREATE_TASK]
      │
      ├── (Policy result == REQUIRES_APPROVAL) ──> pending_approval
      │                                                │
      │                                       [POST /approve by Supervisor]
      │                                                │
      └── (Policy result == ALLOW) ────────────────────┴──> open
                                                             │
                                                    [POST /assign by Supervisor]
                                                             │
                                                             ▼
                                                         assigned
                                                             │
                                                    [POST /start by Tech/Supervisor]
                                                             │
                                                             ▼
                                                        in_progress
                                                             │
                                                    [POST /complete by Tech]
                                                             │
                                                             ▼
                                                    awaiting_verification
```

*Note: Slice F explicitly stops at `awaiting_verification`. It does NOT mark the Incident as `RESOLVED` (which belongs to Slice G verification).*

---

## Policy Gate & Preerequisite Enforcement
Before creating or mutating a Task, Rust verifies that:
1. Incident exists.
2. Latest Gemini Understanding exists.
3. Latest OKF Context exists.
4. Latest Laya Decision exists.
5. Latest Policy Evaluation exists.
6. Policy Evaluation result permits the requested action (`CREATE_TASK`, `ASSIGN_TASK`, `NOTIFY_ASSIGNEE`).
7. Policy Evaluation has not become stale (`POLICY_UNAVAILABLE` or `POLICY_CONFLICT`).
8. Acting user possesses required authority (`Supervisor` / `FacilitiesManager` for approval/assignment).

If any prerequisite fails or policy explicitly denies/escalates, execution is blocked immediately and a safe deterministic error is returned.

---

## Human Approval Flow
- If policy returns `REQUIRES_APPROVAL`, task initial status is `pending_approval`.
- Human approval requires `POST /api/v1/tasks/{id}/approve` with `x-actor-authority` of `Supervisor`, `FacilitiesManager`, `EmergencyManager`, or `System`.
- `Student` or `Technician` approval attempts return `403 FORBIDDEN` (`UNAUTHORIZED_ACTOR`).
- Approvals record an auditable `task_approvals` entry and update status to `open`.

---

## Deterministic Assignment Engine
- Assignment uses transparent, deterministic scoring matching technician roles, teams, active status, and workload capacity.
- Evaluates eligible active technicians in roster (`tech-hvac-01`, `tech-elec-01`, `tech-plumb-01`, `tech-avit-01`, `tech-gen-01`).
- If no eligible active technician exists or requested technician is inactive, returns `422 UNPROCESSABLE_ENTITY` (`NO_ELIGIBLE_ASSIGNEE`).
- No random, unvalidated, or LLM-generated assignments.

---

## Transaction Boundaries & Audit
All state-changing operations run inside database transactions:
- Task creation + `TASK_CREATED` audit event
- Task approval + `TASK_APPROVED` audit event
- Task assignment + `TASK_ASSIGNED` audit event + `TASK_NOTIFICATION_RECORDED` audit event
- Task start + `TASK_STARTED` audit event
- Task completion + `TASK_COMPLETED` audit event

If any step fails, the transaction rolls back cleanly.

---

## API Endpoints
- `POST /api/v1/incidents/{id}/task`: Create task from policy evaluation
- `GET /api/v1/tasks`: List tasks (supports query filtering)
- `GET /api/v1/tasks/{id}`: Fetch task details with traceability chain
- `POST /api/v1/tasks/{id}/approve`: Approve pending task
- `POST /api/v1/tasks/{id}/assign`: Assign task to technician
- `POST /api/v1/tasks/{id}/start`: Start task execution
- `POST /api/v1/tasks/{id}/complete`: Complete task (transitions to `awaiting_verification`)

---

## Evaluation & Test Execution
- **Rust Unit & Integration Tests**: 20/20 test cases passing in `services/api` (`cargo test`), verifying Invariants 12 through 20.
- **Evaluation Dataset**: `evals/datasets/workflow_execution_eval.json` with 20 fixed deterministic test cases.

---

## Out of Scope (Reserved for Later Slices)
- Computer vision & photo evidence verification (Slice G)
- Supervisor resolution verification & outcome learning (Slice G & H)
- External CMMS / WhatsApp / Email delivery channels
- Frontend UI modifications (`apps/web/`)
- CLI command additions (`tools/cli/`)
