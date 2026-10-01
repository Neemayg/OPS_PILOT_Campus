# OpsPilot Phase 4 Event Baseline

## 1. Executive Summary

Phase 4 establishes an **authoritative, typed domain-event foundation** in OpsPilot's Rust Core backend.

While Phase 1-3 established core domain execution, RBAC authority, and multi-database persistence, operational state changes were logged primarily as raw `audit_events` strings without structured outbox persistence or explicit event versioning semantics.

---

## 2. Audit vs. Domain Events Baseline Audit

### Existing Audit System (`audit_events`)
- **Purpose**: Append-only log of user and system actions for audit replay (`log_audit_event`).
- **Structure**: `id`, `event_type`, `resource_type`, `resource_id`, `actor_id`, `timestamp`, `details`.
- **Limitation**: `details` is an unversioned JSON blob; lacks correlation/causation tracking, schema versioning, and outbox delivery flags.

### Phase 4 Domain Event Target (`domain_events`)
- **Purpose**: Typed, versioned representation of authoritative domain state transitions (`INCIDENT_CREATED`, `TASK_COMPLETED`, `VERIFICATION_APPROVED`, etc.) for downstream reactive processing.
- **Structure**: `id`, `event_type`, `aggregate_type`, `aggregate_id`, `actor_id`, `correlation_id`, `causation_id`, `version`, `payload`, `created_at`, `processed`.
- **Atomic Persistence**: Persisted inside the same SQL transaction as domain state mutations via the Transactional Outbox Pattern.
