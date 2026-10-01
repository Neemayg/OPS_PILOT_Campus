# OpsPilot Phase 2 Identity Baseline

## 1. Executive Summary

Phase 2 replaces hardcoded demo actor assumptions (`supervisor-01`, `tech-hvac-01`, `user-01`) with a **backend-controlled identity and authorization foundation**.

---

## 2. Conceptual Identity Model

```text
User ➔ Role ➔ Team ➔ Operational Scope ➔ Backend-Enforced Authorization
```

- **User**: Identified actor record in `users` database table (`id`, `name`, `role`, `team`, `scope`, `is_active`).
- **Role**: Standardized operational authority (`REPORTER`, `TECHNICIAN`, `SUPERVISOR`, `FACILITIES_MANAGER`, `EMERGENCY_MANAGER`, `SYSTEM`).
- **Team**: Functional organization unit (`HVAC`, `Electrical`, `Plumbing`, `AV_IT`, `Facilities Operations`).
- **Operational Scope**: Geographic / organizational boundary (`Science Complex`, `Main Campus`, `Global`).

---

## 3. Seeded Identity Roster

| User ID | Name | Role | Team | Scope | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `user-01` | Dr. Aris Thorne | `REPORTER` | Academic | Science Complex | Active |
| `user-02` | Priya Sharma | `SUPERVISOR` | Facilities Operations | Main Campus | Active |
| `tech-hvac-01` | Dave Miller | `TECHNICIAN` | HVAC | Science Complex | Active |
| `tech-elec-01` | Sarah Jenkins | `TECHNICIAN` | Electrical | Main Campus | Active |
| `tech-plumb-01` | Carlos Ruiz | `TECHNICIAN` | Plumbing | Main Campus | Active |
| `supervisor-01` | Operations Supervisor | `SUPERVISOR` | Facilities Operations | Main Campus | Active |
| `admin-01` | Facilities Manager | `FACILITIES_MANAGER` | Administration | Main Campus | Active |
