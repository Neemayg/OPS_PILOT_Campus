# PROPOSED SHARED CONTRACT (FRONTEND ↔ BACKEND)

This document represents the definitive data boundaries, schemas, and transition logic required by the OpsPilot frontend for successful integration with the FastAPI backend. The current frontend is driven by a mock Zustand layer (`useOpsStore`); this contract represents what the real API adapter will require.

---

## 1. CORE DATA MODELS

### 1.1 Incident
The primary operational object.
```typescript
interface Incident {
  id: string; // e.g. "OP-2048"
  status: IncidentStatus;
  priority?: "P1" | "P2" | "P3" | "P4";
  reporterId: string;
  ownerId?: string;
  createdAt: string; // ISO-8601
  
  // Phase 1: Signal
  originalSignal: string;
  
  // Phase 2: Understanding
  extractedSignal?: {
    location?: string;
    asset?: string;
    issue?: string;
    category?: string;
    language?: string;
    confidence?: "High" | "Medium" | "Low";
  };
  
  // Phase 3: Context
  context?: OperationalContext;
  
  // Phase 4: Decision
  decision?: Decision;
  
  // Lifecycle Tracking
  events: IncidentEvent[]; // Should be chronologically ordered
  
  // Execution linking
  taskId?: string; // Set when task is created
}
```

### 1.2 Task
The unit of execution for a Technician.
```typescript
interface Task {
  id: string; // e.g. "TASK-812"
  incidentId: string; // Foreign Key to Incident
  title: string;
  assigneeId?: string;
  teamId?: string;
  status: TaskStatus;
  evidence: Evidence[];
}
```

### 1.3 IncidentEvent (Audit / Timeline)
The source of truth for the chronological timeline and Replay view.
```typescript
interface IncidentEvent {
  id: string;
  timestamp: string; // ISO-8601
  type: EventType;
  actor: {
    name: string;
    role: "Reporter" | "Technician" | "Supervisor" | "System" | "AI";
  };
  description: string;
  metadata?: Record<string, any>;
}
```

### 1.4 Outcome (Operational Memory)
The finalized record of a verified resolution.
```typescript
interface Outcome {
  id: string;
  incidentId: string;
  taskId?: string;
  assetId?: string;
  locationId?: string;
  type: "RESOLVED" | "PARTIALLY_RESOLVED" | "NOT_RESOLVED";
  summary: string;
  verifiedBy: string; // Name/ID of Supervisor
  verifiedAt: string; // ISO-8601
  evidenceReferences?: string[]; // IDs of Evidence objects
  resolutionAction?: string;
}
```

### 1.5 OperationalContext (OKF Boundary)
The environmental context surrounding an incident.
```typescript
interface OperationalContext {
  location?: Location; // { id, organization, building, floor, room }
  asset?: Asset;       // { id, name, type, status, lastMaintenance }
  assetHistory?: Array<{
    id: string;
    title: string;
    status: string;
    resolvedAgo: string;
  }>;
  relevantProcedures?: string[]; // Array of SOP references/URLs
}
```

### 1.6 Evidence
```typescript
interface Evidence {
  id: string;
  type: "Photo" | "Video" | "Note" | "Voice";
  url?: string;
  text?: string;
  capturedAt: string;
  capturedBy: string;
}
```

### 1.7 Decision & PolicyResult
```typescript
interface Decision {
  recommendedPriority: "P1"|"P2"|"P3"|"P4";
  recommendedTeamId: string;
  recommendedTechnicianId?: string;
  escalationRequired: boolean;
  approvalRequired: boolean;
  confidence: number; // 0-100
  rationale: string;
  policyResult?: PolicyResult;
}

interface PolicyResult {
  ruleMatched: string;
  requiresSupervisorApproval: boolean;
  message: string;
}
```

---

## 2. ENUMS & STATE LIFECYCLES

### 2.1 Incident Lifecycle (IncidentStatus)
The exact canonical path mapped in the frontend.

| Status | Triggering Action |
| --- | --- |
| `NEW` | `reportIncident()` |
| `UNDERSTANDING` | `startUnderstanding()` |
| `CONTEXTUALIZED` | `gatherContext()` |
| `DECISION_PENDING` | Context gathering completes |
| `AWAITING_APPROVAL` | `generateDecision()` |
| `ASSIGNED` | `approveDecision()` |
| `IN_PROGRESS` | `startTask()` (from Technician) |
| `AWAITING_VERIFICATION` | `completeTask()` (from Technician) |
| `RESOLVED` | `verifyResolution(result="RESOLVED")` |
| `CLOSED` | `closeIncident()` |

**Branch States:**
- `REWORK_REQUIRED`: Triggered when `verifyResolution` is `PARTIALLY_RESOLVED` or `NOT_RESOLVED`. (Next valid transition is back to `IN_PROGRESS`).
- `BLOCKED`: Task cannot be completed due to physical constraints.

### 2.2 Task Lifecycle (TaskStatus)
| Status | Triggering Action |
| --- | --- |
| `Unassigned` | Created without an assignee |
| `Assigned` | `approveDecision()` populates assignee |
| `Accepted` | `acceptTask()` |
| `In Progress` | `startTask()` |
| `Blocked` | `markTaskBlocked()` |
| `Completed` | `completeTask()` |

### 2.3 Event Types (EventType)
The Replay and Analytics modules derive from these exactly:
- `SIGNAL_RECEIVED`
- `UNDERSTANDING_STARTED`
- `UNDERSTANDING_COMPLETE`
- `CONTEXT_GATHERING`
- `CONTEXT_ASSEMBLED`
- `DECISION_GENERATED`
- `APPROVAL_REQUESTED`
- `DECISION_APPROVED`
- `TASK_ASSIGNED`
- `TASK_ACCEPTED`
- `WORK_STARTED`
- `TASK_BLOCKED`
- `WORK_RESUMED`
- `EVIDENCE_ADDED`
- `TASK_COMPLETED`
- `RESOLUTION_CONFIRMED`
- `VERIFICATION_FAILED`
- `OUTCOME_RECORDED`
- `INCIDENT_CLOSED`

---

## 3. FRONTEND CONTRACT GAPS (Needs Backend Alignment)

1. **Analytical Aggregations:** 
   - *Current Mock:* Calculates Rework Rate, Resolution Time, and Volumes by parsing arrays locally in JSX/selectors.
   - *Backend Requirement:* We need endpoints like `GET /api/v1/analytics/overview` returning pre-calculated aggregations to handle DB scale.
2. **Context Memory Injection:**
   - *Current Mock:* Prepends `Outcome` summaries to `context.assetHistory` upon verification.
   - *Backend Requirement:* Laya/OKF must natively append resolved Outcomes back into the `Asset` context schema for future retrieval.
3. **Graph Relationships:**
   - *Current Mock:* Derives nodes linearly from the active `Incident` store object.
   - *Backend Requirement:* A lightweight semantic endpoint or GraphQL query to pull immediate neighbor nodes of an Incident (Incident -> Asset -> Outcomes -> Technicians).

---

## 4. API ADAPTER BOUNDARY PREPARATION
The frontend is built to swap the `Zustand` engine for a `React Query` + `Axios` pattern cleanly. 
We have scaffolded `apps/web/src/domain/api/client.ts` to represent the network edge. 

Environment switching is supported via:
`NEXT_PUBLIC_API_URL` (Defaults to mock if undefined).
