# OpsPilot Pilot Readiness Specification — Phase 12

## Product Thesis
OpsPilot is an AI-native Operational Intelligence & Execution Layer for physical organizations.

## Core Closed-Loop Verification

```
Signal ──> Understand ──> Context ──> Decide ──> Govern ──> Act ──> Verify ──> Outcome ──> Memory
```

## Readiness Assessment Matrix

| Domain | Capability | Status | Category | Evidence |
|---|---|---|---|---|
| **Signal Intake** | Webhook & PWA Multimodal Ingestion | Mature | `VERIFIED` | `POST /api/v1/incidents`, `ingest_webhook` |
| **AI Understanding** | Gemini Natural Language Extraction | Mature | `VERIFIED` | `POST /understand`, fallback presets |
| **Context Engine** | OKF Context & Asset History Assembly | Mature | `VERIFIED` | `POST /context`, `get_asset_history` |
| **Decision Engine** | Laya Typed Priority/Routing Recommendation | Mature | `VERIFIED` | `POST /decision`, `laya.rs` |
| **Policy Engine** | Deterministic Approval & SLA Governance | Mature | `VERIFIED` | `POST /policy-evaluation`, 11 policy tests |
| **Task Execution** | Technician Assignment & State Machine | Mature | `VERIFIED` | `POST /tasks`, workflow integration |
| **Offline Sync** | Field Evidence Capture & Queue Drain | Mature | `VERIFIED` | `offlineSync.ts`, Topbar sync badges |
| **Verification** | Evidence Review & Verification | Mature | `VERIFIED` | `POST /verify`, verification tests |
| **Outcome & Memory** | Outcome Recording & Graph Memory | Mature | `VERIFIED` | `get_asset_history`, replay tests |
| **Enterprise Auth** | OIDC Provider & JWT Signing | Defined | `NOT YET VERIFIED` | `AuthenticatedActor` header resolution |
| **Cloud DB** | Managed PostgreSQL Cluster | Defined | `DOCUMENTED ONLY` | Dual SQLite/PostgreSQL migrations |

## Deferred Capabilities (Intentionally Out of Scope for First Pilot)
- Multi-hop autonomous graph reasoning across multi-site enterprise topologies.
- Native mobile iOS/Android app store wrappers (PWA serves field requirements).
- Automated AI dispatch without human supervisor approval on P1 incidents.
