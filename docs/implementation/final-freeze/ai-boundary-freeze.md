# OpsPilot — AI Boundary Freeze Specification

## Status: FROZEN

This document establishes the strict separation between AI models, Deterministic Governance, and Operational Execution.

---

## 1. Authoritative AI Boundaries

```
                 SIGNAL (User Input)
                         │
                         ▼
        ┌──────────────────────────────────┐
        │  Gemini 2.5 Flash / 2.0 Flash    │  <- UNDERSTAND ONLY
        │  Multilingual Signal Understanding│
        └──────────────────────────────────┘
                         │
                         ▼
        ┌──────────────────────────────────┐
        │  Operational Context Engine      │  <- OKF Knowledge Assembly
        └──────────────────────────────────┘
                         │
                         ▼
        ┌──────────────────────────────────┐
        │  Laya Operational Decision Engine│  <- DECIDE ONLY
        │  Typed Decision Recommendations  │
        └──────────────────────────────────┘
                         │
                         ▼
        ┌──────────────────────────────────┐
        │  Deterministic Policy Engine     │  <- GOVERN ONLY (Rust Code)
        │  Rule Precedence Tiers 1-7       │
        └──────────────────────────────────┘
                         │
                         ▼
        ┌──────────────────────────────────┐
        │  Workflow Execution Engine       │  <- ACT ONLY (Rust Backend)
        └──────────────────────────────────┘
```

---

## 2. Hard Boundaries & Invariants
- **Gemini = Understanding Only**: Gemini parses raw unstructured signals into candidate entities and summaries. It NEVER makes operational decisions or authorizes tasks.
- **Laya = Decision Only**: Laya outputs typed decision primitives (`recommended_priority`, `recommended_routing`, `requires_approval`). It CANNOT directly execute state transitions or bypass policy.
- **Policy Engine = Pure Code Governance**: Governance is 100% deterministic Rust code (`PolicyEvaluator`). AI suggestions are inputs to policy evaluation, never authoritative commands.
- **No Third AI Model**: Only Gemini (Understand) and Laya (Decide) exist in the backend architecture. No extra frameworks, vector databases, or agentic loops.
- **No Client AI Access**: Neither Next.js PWA nor Rust CLI make direct calls to Gemini or Laya APIs. The Rust API backend is the sole integration gateway.
