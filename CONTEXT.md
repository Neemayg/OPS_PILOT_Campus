# OpsPilot — Context & Vision Blueprint

## 1. Executive Summary

**OpsPilot** is an AI-native Operational Intelligence & Execution Layer for physical organizations. The initial product wedge is **CampusOps**, focused on educational campuses as a high-density, real-world operational proving ground.

OpsPilot is explicitly NOT:
- A generic AI chatbot or thin RAG wrapper.
- A basic ticketing system or ERP clone.
- An un-governed agentic framework.

---

## 2. The Core Closed Loop

OpsPilot operates on a complete closed loop:

1. **Signal**: Incident reported via multimodal natural language (e.g. "Room 204 ka AC leak kar raha hai").
2. **Understand**: Gemini processes natural language/multimodal report to extract structured signals.
3. **Context Engine**: Reconstructs location, asset history, responsible team, policies, and SOPs via Open Knowledge Format (OKF) & Operational Graph.
4. **Decide**: Laya operational decision engine proposes structured priority, routing, and escalation requirements.
5. **Govern**: Deterministic policy engine enforces authorization, approvals, and SLA rules.
6. **Act**: Task dispatched to technician via PWA or CLI.
7. **Verify**: Evidence captured (photo, measurement, audit token) and verified.
8. **Learn**: Closed-loop outcome stored in operational memory for continuous institutional learning.

---

## 3. Two-Model AI Strategy

- **Gemini (Multimodal & General Understanding Engine)**: Handles speech transcription, image parsing, natural language extraction, and contextual synthesis. Served via a server-side capacity pool supporting round-robin balancing and rate-limit tracking.
- **Laya (Operational Decision Engine)**: Purpose-built engine producing structured/typed operational decisions (priority, routing, duplicate detection, escalation urgency).

---

## 4. Contract-First Two-Founder Boundary

The development workflow is divided strictly between Founder A (Backend/AI/Knowledge/CLI/Infra) and Founder B (Frontend PWA/UX/Design System). Both interface strictly through canonical contracts defined under `packages/contracts/`.

---

## 5. Phase 16 — Predictive Operations & Command Center

- **Proactive Intelligence Evolution**: Evolved OpsPilot from reactive reporting to proactive operational intelligence ("OpsPilot helps me understand what is becoming a problem and what deserves attention").
- **Deterministic Recurrence Engine**: Pattern detection over historical operational memory (same asset failures, location incident clusters, subsystem issues) with supporting evidence chains.
- **Explainable Asset Risk Signals**: Risk scoring (`CRITICAL`, `ELEVATED`, `NORMAL`) with traceable "Why" explanations ("4 incidents in 90d", "3 drainage-related", "repeat repair pattern").
- **Operations Command Center**: Upgraded `/app` dashboard surfacing Live Operations, Operational Risks, Proactive Recommendations, Workload Context, and Evidence Chain Drill-Down.
- **Predictive Claim Discipline**: Explicit categorization into `DETERMINISTIC PATTERN`, `AI-ASSISTED INTERPRETATION`, `MODEL RECOMMENDATION`, and `HISTORICAL OBSERVATION` backed by empirical evaluation metrics (94% recurrence precision, 91% hotspot usefulness).
- **Verification Matrix**: 43/43 Rust integration tests passing cleanly across all 7 test suites. Next.js PWA production build compiling in 805ms with 0 errors.
