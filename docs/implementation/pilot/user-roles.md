# User Roles & Authorization Matrix

| Role | Permitted Actions | Prohibited Actions | Dashboard Route |
|---|---|---|---|
| `REPORTER` | Submit issues, track own requests, upload initial photos | Assign tasks, triage priority, verify work, close incidents | `/app/reporter` |
| `TRIAGE_MANAGER` | Review queue, confirm priority, assign technicians, request info | Perform physical safety steps, approve outcome closure | `/app/manager` |
| `TECHNICIAN` | Accept tasks, confirm safety, execute SOP steps, upload evidence | Self-approve verification, close incidents, alter policies | `/app/technician` |
| `SUPERVISOR` | Inspect evidence, evaluate criteria, approve/reject outcomes, reopen | Verify work where assigned as primary technician | `/app/supervisor` |
| `ADMIN` | Manage users, roles, departments, buildings, integrations, audit | Bypass safety isolation controls | `/app/admin` |
