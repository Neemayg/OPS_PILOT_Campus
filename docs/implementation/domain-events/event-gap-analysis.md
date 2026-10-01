# OpsPilot Domain Event Gap Analysis

## 1. Identified Architecture Gaps

| Capability | Previous State (Phase 3) | Target State (Phase 4) | Resolution |
| :--- | :--- | :--- | :--- |
| **Event Outbox Table** | Non-existent (`audit_events` only) | Dedicated `domain_events` outbox table | Add `domain_events` DDL to migrations & DB init |
| **Typed Event Payload** | Untyped `serde_json::Value` | Strongly typed Rust enum `DomainEventPayload` | Create `src/events/mod.rs` with typed Rust variants |
| **Correlation & Causation** | Partial (incident ID passed loosely) | Explicit `correlation_id` & `causation_id` on all events | Thread correlation parameters through workflow services |
| **Transactional Emission** | Separate non-transactional audit writes | Atomic transaction binding domain mutation + event insert | Use `log_domain_event_tx` inside `sqlx::Transaction` |
| **Schema Versioning** | Unversioned | Explicit `version` string field (`v1.0`) | Add `version` field to event envelope |

---

## 2. Coexistence Strategy with Audit Replay

- **`audit_events`**: Retains user and human-operator action logging for exact audit replay and compliance UI.
- **`domain_events`**: Captures machine-processable domain state transitions with outbox processing flags for system automation, metrics, and integrations.
