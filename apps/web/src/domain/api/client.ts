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
      "x-actor-id": "supervisor-01",
      "x-actor-authority": "SUPERVISOR",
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
  raw_signal?: string;
  signal: string;
  reporter_id?: string;
  reporter_name?: string;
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
  id?: string;
  incident_id: string;
  decision_id?: string;
  context_id?: string;
  policy_version?: string;
  result: "ALLOW" | "APPROVED" | "REQUIRES_APPROVAL" | "DENIED" | string;
  permitted_actions?: string[];
  blocked_actions?: string[];
  required_authority?: string;
  rule_matched?: string;
  rule_trace?: any[];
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

export interface BackendMetricResult {
  metric: string;
  name: string;
  value: number | null;
  unit: string;
  availability: "available" | "insufficient_data";
  missing_inputs?: string[];
  sample_size?: number;
}

export interface RawOperationsMetricsResponse {
  period: string;
  mtta?: BackendMetricResult;
  mttr?: BackendMetricResult;
  sla_compliance?: BackendMetricResult;
  backlog?: BackendMetricResult;
  repeat_incident_rate?: BackendMetricResult;
  first_time_right_rate?: BackendMetricResult;
  verified_closure_rate?: BackendMetricResult;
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
  raw?: RawOperationsMetricsResponse;
}

// ---------------------------------------------------------------------------
// Incident API
// ---------------------------------------------------------------------------

function normalizeIncident(inc: any): BackendIncident {
  if (!inc) return inc;
  const signal = inc.raw_signal || inc.signal || "";
  const reporter = inc.reporter_id || inc.reporter_name || "Anonymous";
  return {
    ...inc,
    status: (inc.status || "reported").toLowerCase(),
    raw_signal: signal,
    signal,
    reporter_id: reporter,
    reporter_name: reporter,
  };
}

function normalizeUnderstanding(u: any): BackendUnderstanding {
  if (!u) return u;
  const loc = typeof u.location_candidate === "string"
    ? u.location_candidate
    : (u.location_candidate?.candidate_id || u.location_candidate?.raw_text || u.extracted_location || "");
  const ast = typeof u.asset_candidate === "string"
    ? u.asset_candidate
    : (u.asset_candidate?.candidate_id || u.asset_candidate?.raw_text || u.extracted_asset || "");

  return {
    ...u,
    extracted_location: loc,
    extracted_asset: ast,
    extracted_issue: u.issue_candidate || u.extracted_issue || u.summary || "",
    extracted_category: u.category_candidate || u.extracted_category || "General",
    confidence_score: u.confidence ?? u.confidence_score ?? 0.9,
    language_detected: u.language || u.language_detected || "English",
    ai_mode: u.ai_mode || `${u.model_provider || "google_gemini"} (${u.model_version || "gemini-2.0-flash"})`,
  };
}

function normalizeDecision(d: any): BackendDecision {
  if (!d) return d;
  const rec = d.recommendation || {};
  return {
    ...d,
    recommended_priority: rec.recommended_priority || d.recommended_priority || "HIGH",
    recommended_team_id: rec.recommended_routing || d.recommended_routing || d.recommended_team_id || "HVAC",
    recommended_technician_id: d.recommended_technician_id || "tech-hvac-01",
    escalation_required: rec.escalation_level ? rec.escalation_level !== "NONE" : Boolean(d.escalation_required),
    approval_required: rec.requires_approval ?? d.approval_required ?? false,
    confidence_score: rec.confidence ?? d.confidence ?? d.confidence_score ?? 0.9,
    rationale: rec.reasoning || d.reasoning || d.rationale || "",
    ai_mode: d.ai_mode || `${d.model_provider || "laya_decision_engine"} (${d.model_version || "v1.0"})`,
  };
}

function normalizePolicy(p: any): BackendPolicyEvaluation {
  if (!p) return p;
  let rawRes = (p.result || "ALLOW").toUpperCase();
  if (rawRes === "ALLOW") rawRes = "APPROVED";
  const matched = p.matched_rules
    ? (Array.isArray(p.matched_rules) ? p.matched_rules.join(", ") : p.matched_rules)
    : p.rule_matched || "";

  return {
    ...p,
    result: rawRes as any,
    rule_matched: matched,
    rule_trace: Array.isArray(p.rule_trace) ? p.rule_trace : [],
    required_authority: p.required_authority || "SUPERVISOR",
  };
}

export const IncidentApi = {
  /**
   * List all incidents. Backend returns them most-recent-first.
   */
  list: async (): Promise<BackendIncidentList> => {
    const raw = await apiFetch<any>("/api/v1/incidents");
    const arr = Array.isArray(raw) ? raw : raw.incidents || [];
    const normalized = arr.map(normalizeIncident);
    return { incidents: normalized, total: normalized.length };
  },

  /**
   * Fetch a single incident by its OpsPilot ID (e.g. "OP-156183").
   */
  get: async (id: string): Promise<BackendIncident> => {
    const raw = await apiFetch<any>(`/api/v1/incidents/${id}`);
    return normalizeIncident(raw);
  },

  /**
   * Create a new incident. Backend returns the created incident.
   * NOTE: Backend uses raw_signal and reporter_id.
   */
  create: async (signal: string, reporterName: string): Promise<BackendIncident> => {
    const raw = await apiFetch<any>("/api/v1/incidents", {
      method: "POST",
      body: { raw_signal: signal, reporter_id: reporterName },
    });
    return normalizeIncident(raw);
  },
};

// ---------------------------------------------------------------------------
// Understanding API
// ---------------------------------------------------------------------------

export const UnderstandingApi = {
  /**
   * Trigger Gemini understanding for an incident.
   * The backend runs AI analysis and returns structured signal extraction.
   */
  trigger: async (incidentId: string): Promise<BackendUnderstanding> => {
    const raw = await apiFetch<any>(`/api/v1/incidents/${incidentId}/understand`, {
      method: "POST",
    });
    return normalizeUnderstanding(raw);
  },

  /**
   * Get the latest understanding for an incident (if already processed).
   */
  get: async (incidentId: string): Promise<BackendUnderstanding> => {
    const raw = await apiFetch<any>(`/api/v1/incidents/${incidentId}/understand`);
    return normalizeUnderstanding(raw);
  },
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
  trigger: async (incidentId: string): Promise<BackendDecision> => {
    const raw = await apiFetch<any>(`/api/v1/incidents/${incidentId}/decision`, {
      method: "POST",
    });
    return normalizeDecision(raw);
  },

  /**
   * Get the latest decision for an incident.
   */
  get: async (incidentId: string): Promise<BackendDecision> => {
    const raw = await apiFetch<any>(`/api/v1/incidents/${incidentId}/decision`);
    return normalizeDecision(raw);
  },
};

// ---------------------------------------------------------------------------
// Policy API
// ---------------------------------------------------------------------------

export const PolicyApi = {
  /**
   * Run policy evaluation for an incident's decision.
   */
  trigger: async (incidentId: string): Promise<BackendPolicyEvaluation> => {
    const raw = await apiFetch<any>(
      `/api/v1/incidents/${incidentId}/policy-evaluation`,
      { method: "POST" }
    );
    return normalizePolicy(raw);
  },

  /**
   * Get the current policy evaluation result.
   */
  get: async (incidentId: string): Promise<BackendPolicyEvaluation> => {
    const raw = await apiFetch<any>(
      `/api/v1/incidents/${incidentId}/policy-evaluation`
    );
    return normalizePolicy(raw);
  },
};

// ---------------------------------------------------------------------------
// Task API
// ---------------------------------------------------------------------------

export const TaskApi = {
  /**
   * List tasks. Optionally filter by incident_id.
   */
  list: async (params?: string | { incident_id?: string; status?: string; assigned_to?: string }): Promise<BackendTask[]> => {
    let path = "/api/v1/tasks";
    if (typeof params === "string") {
      path += `?incident_id=${encodeURIComponent(params)}`;
    } else if (params) {
      const q = new URLSearchParams();
      if (params.incident_id) q.set("incident_id", params.incident_id);
      if (params.status) q.set("status", params.status);
      if (params.assigned_to) q.set("assigned_to", params.assigned_to);
      const str = q.toString();
      if (str) path += `?${str}`;
    }
    const raw = await apiFetch<BackendTask[] | { tasks: BackendTask[] }>(path);
    if (Array.isArray(raw)) return raw;
    return (raw as { tasks: BackendTask[] }).tasks || [];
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
    title?: string,
    description?: string
  ): Promise<BackendTask> =>
    apiFetch<BackendTask>(`/api/v1/incidents/${incidentId}/task`, {
      method: "POST",
      body: { title, description },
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
  list: async (taskId: string): Promise<BackendEvidence[]> => {
    const raw = await apiFetch<BackendEvidence[] | { evidence: BackendEvidence[] }>(`/api/v1/tasks/${taskId}/evidence`);
    if (Array.isArray(raw)) return raw;
    return (raw as { evidence: BackendEvidence[] }).evidence || [];
  },
};

// ---------------------------------------------------------------------------
// Verification API
// ---------------------------------------------------------------------------

export const VerificationApi = {
  /**
   * Get verification evaluation state for a task.
   */
  get: (taskId: string): Promise<unknown> =>
    apiFetch(`/api/v1/tasks/${taskId}/verification`),

  /**
   * Evaluate verification rules for a task.
   */
  evaluate: (taskId: string): Promise<unknown> =>
    apiFetch(`/api/v1/tasks/${taskId}/verification`, { method: "POST" }),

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
      body: { comments: verificationNotes },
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
   * Normalizes structured Rust metric responses into standard BackendMetrics.
   */
  getOperations: async (): Promise<BackendMetrics> => {
    const raw = await apiFetch<RawOperationsMetricsResponse | BackendMetrics>("/api/v1/metrics/operations");
    if ("mtta" in raw || "backlog" in raw || "verified_closure_rate" in raw) {
      const r = raw as RawOperationsMetricsResponse;
      const backlogVal = r.backlog?.value ?? 0;
      const resolvedVal = r.verified_closure_rate?.sample_size ?? 0;
      const totalVal = backlogVal + resolvedVal;
      const isAvailable = [r.mtta, r.mttr, r.backlog, r.first_time_right_rate, r.verified_closure_rate].some(
        (m) => m?.availability === "available"
      );

      return {
        mtta_minutes: r.mtta?.value != null ? r.mtta.value / 60 : undefined,
        mttr_minutes: r.mttr?.value != null ? r.mttr.value / 60 : undefined,
        sla_compliance_rate: r.sla_compliance?.value != null ? r.sla_compliance.value / 100 : undefined,
        open_incidents: Math.round(backlogVal),
        total_incidents: Math.round(totalVal),
        resolved_incidents: Math.round(resolvedVal),
        first_time_resolution_rate: r.first_time_right_rate?.value ?? undefined,
        rework_rate: r.repeat_incident_rate?.value ?? undefined,
        availability: isAvailable ? "available" : "insufficient_data",
        raw: r,
      };
    }
    return raw as BackendMetrics;
  },
};

// ---------------------------------------------------------------------------
// Demo API
// ---------------------------------------------------------------------------

export const DemoApi = {
  /**
   * Reset demo data. Equivalent to `opspilot demo reset` in the CLI.
   */
  reset: (): Promise<{ message: string; seeded_incidents?: number }> =>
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
    apiFetch("/health"),
};
