/**
 * OpsPilot API Client — Rust Backend Adapter
 *
 * This is the authoritative network boundary between the Next.js PWA and
 * the Rust OpsPilot Core backend. All data flows through this file.
 *
 * Architecture rule: The PWA is a CLIENT. It NEVER:
 *   - Accesses the database directly
 *   - Calls Gemini or Laya directly
 *   - Contains API keys or backend secrets
 *   - Calculates authorization locally
 *   - Mutates state by guessing — only through backend endpoints
 *
 * The backend remains authoritative for all operational state.
 */

// ---------------------------------------------------------------------------
// Configuration
// ---------------------------------------------------------------------------

export const API_BASE_URL =
  process.env.NEXT_PUBLIC_API_URL || "http://localhost:8000";

export const isMockMode = false; // Real backend is always the target

// ---------------------------------------------------------------------------
// Internal fetch helper
// ---------------------------------------------------------------------------

type FetchOptions = {
  method?: string;
  body?: unknown;
  signal?: AbortSignal;
};

async function apiFetch<T>(path: string, opts: FetchOptions = {}): Promise<T> {
  const { method = "GET", body, signal } = opts;

  const response = await fetch(`${API_BASE_URL}${path}`, {
    method,
    headers: {
      "Content-Type": "application/json",
      Accept: "application/json",
    },
    body: body !== undefined ? JSON.stringify(body) : undefined,
    signal,
  });

  if (!response.ok) {
    let errorMessage = `API error ${response.status}`;
    try {
      const errorBody = await response.json();
      errorMessage = errorBody.error || errorBody.message || errorMessage;
    } catch {
      // Body may not be JSON
    }
    const err = new Error(errorMessage);
    (err as ApiError).status = response.status;
    throw err;
  }

  // 204 No Content — return empty object
  if (response.status === 204) return {} as T;

  return response.json() as Promise<T>;
}

// ---------------------------------------------------------------------------
// Error type
// ---------------------------------------------------------------------------

export interface ApiError extends Error {
  status?: number;
}

export function isApiError(e: unknown): e is ApiError {
  return e instanceof Error && "status" in e;
}

// ---------------------------------------------------------------------------
// Backend response types (snake_case, matching Rust serialization)
// ---------------------------------------------------------------------------

export interface BackendIncident {
  id: string;
  status: string;
  signal: string;
  reporter_name: string;
  location_id?: string;
  asset_id?: string;
  priority?: string;
  created_at: string;
  updated_at: string;
}

export interface BackendIncidentList {
  incidents: BackendIncident[];
  total: number;
}

export interface BackendUnderstanding {
  incident_id: string;
  extracted_location?: string;
  extracted_asset?: string;
  extracted_issue?: string;
  extracted_category?: string;
  confidence_score?: number;
  language_detected?: string;
  ai_mode: string;
  created_at: string;
}

export interface BackendContext {
  incident_id: string;
  location?: {
    id: string;
    name: string;
    building?: string;
    floor?: string;
    room?: string;
    organization?: string;
  };
  asset?: {
    id: string;
    name: string;
    asset_type?: string;
    status?: string;
    last_maintained_at?: string;
  };
  asset_history?: BackendHistoricalIncident[];
  relevant_procedures?: string[];
  uncertainties?: string[];
  ai_mode: string;
  created_at: string;
}

export interface BackendHistoricalIncident {
  id: string;
  signal: string;
  status: string;
  created_at: string;
}

export interface BackendDecision {
  incident_id: string;
  recommended_priority: string;
  recommended_team_id?: string;
  recommended_technician_id?: string;
  escalation_required: boolean;
  approval_required: boolean;
  confidence_score: number;
  rationale: string;
  ai_mode: string;
  created_at: string;
}

export interface BackendPolicyEvaluation {
  incident_id: string;
  result: "APPROVED" | "REQUIRES_APPROVAL" | "DENIED";
  required_authority?: string;
  rule_matched?: string;
  rule_trace?: string[];
  created_at: string;
}

export interface BackendTask {
  id: string;
  incident_id: string;
  title: string;
  description?: string;
  status: string;
  assigned_to?: string;
  team_id?: string;
  created_at: string;
  updated_at: string;
}

export interface BackendEvidence {
  id: string;
  task_id: string;
  evidence_type: string;
  notes?: string;
  file_path?: string;
  submitted_by: string;
  created_at: string;
}

export interface BackendOutcome {
  id: string;
  incident_id: string;
  task_id?: string;
  resolution_type: "RESOLVED" | "PARTIALLY_RESOLVED" | "NOT_RESOLVED";
  summary?: string;
  verified_by: string;
  verified_at: string;
  rework_count: number;
  resolution_duration_seconds?: number;
}

export interface BackendReplayEvent {
  id: string;
  incident_id: string;
  event_type: string;
  actor: string;
  actor_authority: string;
  metadata?: Record<string, unknown>;
  occurred_at: string;
}

export interface BackendReplay {
  incident_id: string;
  events: BackendReplayEvent[];
  total_events: number;
  duration_seconds?: number;
}

export interface BackendMetrics {
  mtta_minutes?: number;
  mttr_minutes?: number;
  sla_compliance_rate?: number;
  open_incidents: number;
  total_incidents: number;
  resolved_incidents: number;
  first_time_resolution_rate?: number;
  rework_rate?: number;
  availability: "available" | "insufficient_data";
}

// ---------------------------------------------------------------------------
// Incident API
// ---------------------------------------------------------------------------

export const IncidentApi = {
  /**
   * List all incidents. Backend returns them most-recent-first.
   */
  list: (): Promise<BackendIncidentList> =>
    apiFetch<BackendIncidentList>("/api/v1/incidents"),

  /**
   * Fetch a single incident by its OpsPilot ID (e.g. "OP-156183").
   */
  get: (id: string): Promise<BackendIncident> =>
    apiFetch<BackendIncident>(`/api/v1/incidents/${id}`),

  /**
   * Create a new incident. Backend returns the created incident.
   * NOTE: Backend uses snake_case — reporter_name, not reporterName.
   */
  create: (signal: string, reporterName: string): Promise<BackendIncident> =>
    apiFetch<BackendIncident>("/api/v1/incidents", {
      method: "POST",
      body: { signal, reporter_name: reporterName },
    }),
};

// ---------------------------------------------------------------------------
// Understanding API
// ---------------------------------------------------------------------------

export const UnderstandingApi = {
  /**
   * Trigger Gemini understanding for an incident.
   * The backend runs AI analysis and returns structured signal extraction.
   */
  trigger: (incidentId: string): Promise<BackendUnderstanding> =>
    apiFetch<BackendUnderstanding>(`/api/v1/incidents/${incidentId}/understand`, {
      method: "POST",
    }),

  /**
   * Get the latest understanding for an incident (if already processed).
   */
  get: (incidentId: string): Promise<BackendUnderstanding> =>
    apiFetch<BackendUnderstanding>(`/api/v1/incidents/${incidentId}/understand`),
};

// ---------------------------------------------------------------------------
// Context API
// ---------------------------------------------------------------------------

export const ContextApi = {
  /**
   * Trigger OKF context assembly for an incident.
   */
  trigger: (incidentId: string): Promise<BackendContext> =>
    apiFetch<BackendContext>(`/api/v1/incidents/${incidentId}/context`, {
      method: "POST",
    }),

  /**
   * Get the assembled context for an incident.
   */
  get: (incidentId: string): Promise<BackendContext> =>
    apiFetch<BackendContext>(`/api/v1/incidents/${incidentId}/context`),
};

// ---------------------------------------------------------------------------
// Decision API
// ---------------------------------------------------------------------------

export const DecisionApi = {
  /**
   * Trigger Laya decision engine for an incident.
   */
  trigger: (incidentId: string): Promise<BackendDecision> =>
    apiFetch<BackendDecision>(`/api/v1/incidents/${incidentId}/decision`, {
      method: "POST",
    }),

  /**
   * Get the latest decision for an incident.
   */
  get: (incidentId: string): Promise<BackendDecision> =>
    apiFetch<BackendDecision>(`/api/v1/incidents/${incidentId}/decision`),
};

// ---------------------------------------------------------------------------
// Policy API
// ---------------------------------------------------------------------------

export const PolicyApi = {
  /**
   * Run policy evaluation for an incident's decision.
   */
  trigger: (incidentId: string): Promise<BackendPolicyEvaluation> =>
    apiFetch<BackendPolicyEvaluation>(
      `/api/v1/incidents/${incidentId}/policy-evaluation`,
      { method: "POST" }
    ),

  /**
   * Get the current policy evaluation result.
   */
  get: (incidentId: string): Promise<BackendPolicyEvaluation> =>
    apiFetch<BackendPolicyEvaluation>(
      `/api/v1/incidents/${incidentId}/policy-evaluation`
    ),
};

// ---------------------------------------------------------------------------
// Task API
// ---------------------------------------------------------------------------

export const TaskApi = {
  /**
   * List tasks. Optionally filter by incident_id.
   */
  list: (incidentId?: string): Promise<{ tasks: BackendTask[]; total: number }> => {
    const qs = incidentId ? `?incident_id=${incidentId}` : "";
    return apiFetch(`/api/v1/tasks${qs}`);
  },

  /**
   * Get a specific task by ID.
   */
  get: (taskId: string): Promise<BackendTask> =>
    apiFetch<BackendTask>(`/api/v1/tasks/${taskId}`),

  /**
   * Create a task for an incident.
   */
  create: (
    incidentId: string,
    title: string,
    assignedTo: string,
    teamId: string
  ): Promise<BackendTask> =>
    apiFetch<BackendTask>(`/api/v1/incidents/${incidentId}/task`, {
      method: "POST",
      body: { title, assigned_to: assignedTo, team_id: teamId },
    }),

  /**
   * Approve a task (Supervisor action).
   */
  approve: (taskId: string, approvedBy: string): Promise<BackendTask> =>
    apiFetch<BackendTask>(`/api/v1/tasks/${taskId}/approve`, {
      method: "POST",
      body: { approved_by: approvedBy },
    }),

  /**
   * Assign a task to a technician.
   */
  assign: (taskId: string, assignedTo: string): Promise<BackendTask> =>
    apiFetch<BackendTask>(`/api/v1/tasks/${taskId}/assign`, {
      method: "POST",
      body: { assigned_to: assignedTo },
    }),

  /**
   * Start a task (Technician action).
   */
  start: (taskId: string, startedBy: string): Promise<BackendTask> =>
    apiFetch<BackendTask>(`/api/v1/tasks/${taskId}/start`, {
      method: "POST",
      body: { started_by: startedBy },
    }),

  /**
   * Mark a task complete (Technician action).
   */
  complete: (taskId: string, completedBy: string): Promise<BackendTask> =>
    apiFetch<BackendTask>(`/api/v1/tasks/${taskId}/complete`, {
      method: "POST",
      body: { completed_by: completedBy },
    }),
};

// ---------------------------------------------------------------------------
// Evidence API
// ---------------------------------------------------------------------------

export const EvidenceApi = {
  /**
   * Submit evidence for a task.
   */
  submit: (
    taskId: string,
    evidenceType: string,
    submittedBy: string,
    notes?: string
  ): Promise<BackendEvidence> =>
    apiFetch<BackendEvidence>(`/api/v1/tasks/${taskId}/evidence`, {
      method: "POST",
      body: {
        evidence_type: evidenceType,
        submitted_by: submittedBy,
        notes,
      },
    }),

  /**
   * List all evidence for a task.
   */
  list: (taskId: string): Promise<{ evidence: BackendEvidence[] }> =>
    apiFetch(`/api/v1/tasks/${taskId}/evidence`),
};

// ---------------------------------------------------------------------------
// Verification API
// ---------------------------------------------------------------------------

export const VerificationApi = {
  /**
   * Verify a task resolution. The backend evaluates evidence and determines outcome.
   */
  verify: (
    taskId: string,
    verifiedBy: string,
    verificationNotes?: string
  ): Promise<BackendOutcome> =>
    apiFetch<BackendOutcome>(`/api/v1/tasks/${taskId}/verify`, {
      method: "POST",
      body: { verified_by: verifiedBy, notes: verificationNotes },
    }),

  /**
   * Request rework (verification failed).
   */
  requestRework: (taskId: string, requestedBy: string, reason: string): Promise<void> =>
    apiFetch(`/api/v1/tasks/${taskId}/rework`, {
      method: "POST",
      body: { requested_by: requestedBy, reason },
    }),
};

// ---------------------------------------------------------------------------
// Outcome / Memory API
// ---------------------------------------------------------------------------

export const OutcomeApi = {
  /**
   * Get the outcome for an incident.
   */
  getForIncident: (incidentId: string): Promise<BackendOutcome> =>
    apiFetch<BackendOutcome>(`/api/v1/incidents/${incidentId}/outcome`),

  /**
   * Get the outcome for a task.
   */
  getForTask: (taskId: string): Promise<BackendOutcome> =>
    apiFetch<BackendOutcome>(`/api/v1/tasks/${taskId}/outcome`),
};

// ---------------------------------------------------------------------------
// Replay API
// ---------------------------------------------------------------------------

export const ReplayApi = {
  /**
   * Get the full audit replay for an incident.
   * Returns chronological events from backend audit log.
   * Do NOT reconstruct timelines from frontend state.
   */
  get: (incidentId: string): Promise<BackendReplay> =>
    apiFetch<BackendReplay>(`/api/v1/incidents/${incidentId}/replay`),
};

// ---------------------------------------------------------------------------
// Metrics API
// ---------------------------------------------------------------------------

export const MetricsApi = {
  /**
   * Get operational metrics from the backend.
   * If availability === "insufficient_data", display "Insufficient data" in UI.
   * NEVER display 0 when the backend returns insufficient_data.
   */
  getOperations: (): Promise<BackendMetrics> =>
    apiFetch<BackendMetrics>("/api/v1/metrics/operations"),
};

// ---------------------------------------------------------------------------
// Demo API
// ---------------------------------------------------------------------------

export const DemoApi = {
  /**
   * Reset demo data. Equivalent to `opspilot demo reset` in the CLI.
   */
  reset: (): Promise<{ message: string }> =>
    apiFetch("/api/v1/demo/reset", { method: "POST" }),
};

// ---------------------------------------------------------------------------
// Health API
// ---------------------------------------------------------------------------

export const HealthApi = {
  /**
   * Check if the backend is reachable.
   */
  check: (): Promise<{ status: string }> =>
    apiFetch("/api/v1/health"),
};
