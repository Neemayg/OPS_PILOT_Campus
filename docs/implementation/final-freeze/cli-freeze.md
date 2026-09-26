# OpsPilot — Rust CLI Control Plane Freeze Specification

## Status: FROZEN

This document locks the command structure, output formatting, and API client design of the Rust CLI (`tools/cli`).

---

## 1. CLI Control Plane Guarantees
- **Pure API Client**: Communicates exclusively with `services/api` via HTTP REST endpoints.
- **Zero Business Logic**: Contains no workflow rules, policy rules, database connections, or AI provider credentials.
- **Dual Output Support**: Default human-readable terminal layout and raw `--json` formatting.

---

## 2. Command Tree Reference
- `opspilot status`
- `opspilot incident list` / `inspect` / `understand`
- `opspilot context show <incident-id>`
- `opspilot decision show <incident-id>`
- `opspilot policy show <incident-id>`
- `opspilot task list` / `inspect` / `approve` / `assign` / `start` / `complete`
- `opspilot evidence list <task-id>`
- `opspilot verification show <task-id>`
- `opspilot outcome show <incident-id>`
- `opspilot replay <incident-id>`
- `opspilot memory asset` / `location` / `technician`
- `opspilot metrics`
- `opspilot demo` / `opspilot demo reset`
