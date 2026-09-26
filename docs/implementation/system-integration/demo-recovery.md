# OpsPilot — Demo Recovery & Disaster Plan

## Overview
This document outlines standard operating procedures (SOPs) for instant recovery during live presentations or hackathon judging if dependencies or local environments encounter issues.

---

## Recovery Scenarios & Playbooks

### Scenario A: Local Database Corrupted or Stale State
- **Symptom**: Unrelated incidents or failed constraints during demo run.
- **Recovery Command**:
  ```bash
  opspilot demo reset
  ```
- **Execution Time**: ~100ms.
- **Result**: Clears all operational tables (`incidents`, `tasks`, `evidence`, `outcomes`, `audit_events`) and restores clean demo state.

---

### Scenario B: Gemini API Key Rate Limited or Network Down
- **Symptom**: Gemini API request times out or returns HTTP 429/503.
- **Recovery Action**: No manual action needed.
- **System Behavior**: `GeminiCapacityPool` in `services/api` detects network failure and automatically routes to local deterministic parser fallback with `AI MODE: DEMO` log tag.

---

### Scenario C: Laya Service Unavailable
- **Symptom**: Laya FastAPI microservice is offline.
- **Recovery Action**: No manual action needed.
- **System Behavior**: `LayaClient` catches connection failure and generates deterministic rule fallback decision payload (`laya_fallback`) allowing the demo workflow to continue without stopping.

---

### Scenario D: API Port Conflict
- **Symptom**: `address already in use` error when launching `opspilot-api`.
- **Recovery Command**:
  ```bash
  export OPSPILOT_API_URL=http://localhost:8001
  ```
  or kill existing process:
  ```bash
  pkill opspilot-api
  ```
