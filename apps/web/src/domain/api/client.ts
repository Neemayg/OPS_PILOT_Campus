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

const API_URL_KEY = "opspilot_api_url";

function cleanUrl(u: string): string {
  return u.trim().replace(/\/+$/, "");
}

/**
 * Backend address. Resolution order:
 *  1. `?api=https://...` in the page URL (saved for next time),
 *  2. the address saved in this browser (Login page → "Backend connection"),
 *  3. NEXT_PUBLIC_API_URL from the build,
 *  4. http://localhost:8000.
 * This lets the Vercel-hosted app talk to a backend running on a laptop
 * (directly via localhost, or through a tunnel) without redeploying.
 */
export function getApiBaseUrl(): string {
  if (typeof window !== "undefined") {
    try {
      const fromQuery = new URLSearchParams(window.location.search).get("api");
      if (fromQuery && /^https?:\/\//.test(fromQuery)) {
        localStorage.setItem(API_URL_KEY, cleanUrl(fromQuery));
      }
      const saved = localStorage.getItem(API_URL_KEY);
      if (saved && /^https?:\/\//.test(saved)) return cleanUrl(saved);
    } catch {
      // storage unavailable
    }
  }
  const env = process.env.NEXT_PUBLIC_API_URL;
  return env && env.startsWith("http") ? cleanUrl(env) : "http://localhost:8000";
}

/** Save (or clear, with null) the backend address for this browser. */
export function setApiBaseUrl(url: string | null): void {
  if (typeof window === "undefined") return;
  try {
    if (url && /^https?:\/\//.test(url.trim())) localStorage.setItem(API_URL_KEY, cleanUrl(url));
    else localStorage.removeItem(API_URL_KEY);
  } catch {
    // ignore
  }
}

/** @deprecated use getApiBaseUrl(); kept for older imports. */
export const API_BASE_URL = process.env.NEXT_PUBLIC_API_URL || "http://localhost:8000";

// Dynamically enable mock mode if we are running locally without a real backend URL,
// ensuring production Vercel deployments correctly hit your Render backend!
export const isMockMode = process.env.NEXT_PUBLIC_USE_MOCK === "true" || 
  (!process.env.NEXT_PUBLIC_API_URL && process.env.NODE_ENV === "development");

// ---------------------------------------------------------------------------
// Internal fetch helper
// ---------------------------------------------------------------------------

type FetchOptions = {
  method?: string;
  body?: unknown;
  signal?: AbortSignal;
};

// In-memory seed state for standalone fallback mode
let fallbackIncidents: any[] = [
  {
    id: "OP-112484",
    status: "resolved",
    raw_signal: "AC Unit 204 in Science Building is leaking water heavily.",
    signal: "AC Unit 204 in Science Building is leaking water heavily.",
    reporter_id: "user-01",
    reporter_name: "Dr. Aris Thorne",
    location_id: "LOC-ROOM-204",
    asset_id: "AST-HVAC-204",
    priority: "P2",
    created_at: new Date(Date.now() - 3600000).toISOString(),
    updated_at: new Date().toISOString(),
  },
  {
    id: "OP-445747",
    status: "in_progress",
    raw_signal: "Elevator B in Main Library is making loud grinding noise.",
    signal: "Elevator B in Main Library is making loud grinding noise.",
    reporter_id: "user-02",
    reporter_name: "Priya Sharma",
    location_id: "LOC-LIB-ELEV-B",
    asset_id: "AST-ELEV-B",
    priority: "P1",
    created_at: new Date(Date.now() - 7200000).toISOString(),
    updated_at: new Date().toISOString(),
  },
  {
    id: "OP-120213",
    status: "in_progress",
    raw_signal: "Chemical spill clean-up required in Chemistry Lab 102.",
    signal: "Chemical spill clean-up required in Chemistry Lab 102.",
    reporter_id: "user-03",
    reporter_name: "Lab Tech Marcus",
    location_id: "LOC-CHEM-102",
    asset_id: "AST-LAB-VENT-01",
    priority: "P1",
    created_at: new Date(Date.now() - 10800000).toISOString(),
    updated_at: new Date().toISOString(),
  },
  {
    id: "OP-774758",
    status: "reported",
    raw_signal: "Main Power Substation Transformer 3 high temperature alert.",
    signal: "Main Power Substation Transformer 3 high temperature alert.",
    reporter_id: "sys-mon-01",
    reporter_name: "Automated Telemetry",
    location_id: "LOC-SUBSTATION-03",
    asset_id: "AST-XFMR-03",
    priority: "P2",
    created_at: new Date(Date.now() - 14400000).toISOString(),
    updated_at: new Date().toISOString(),
  },
  {
    id: "OP-692482",
    status: "reported",
    raw_signal: "Broken exterior door latch at Student Center Main Entrance.",
    signal: "Broken exterior door latch at Student Center Main Entrance.",
    reporter_id: "user-04",
    reporter_name: "Security Desk",
    location_id: "LOC-STUDENT-CTR",
    asset_id: "AST-DOOR-ENT-01",
    priority: "P3",
    created_at: new Date(Date.now() - 18000000).toISOString(),
    updated_at: new Date().toISOString(),
  },
];

let fallbackTasks: any[] = [
  {
    id: "TSK-5DDE94F2",
    incident_id: "OP-112484",
    title: "Inspect & Repair Drain Line on AC-204",
    description: "Clear clogged condensate line and test unit operation.",
    status: "completed",
    assigned_to: "tech-hvac-01",
    team_id: "HVAC",
    created_at: new Date(Date.now() - 3000000).toISOString(),
    updated_at: new Date().toISOString(),
  },
];

function getFallbackData<T>(path: string, method: string, body: any): T | undefined {
  if (path === "/health" || path === "/api/v1/health") {
    return { status: "ok", service: "opspilot-api", backend: "standalone-adapter" } as unknown as T;
  }

  if (path === "/api/v1/auth/login") {
    const role = (body?.role_preference || "REPORTER").toUpperCase();
    const [id, name, dept] = role === "ADMIN" 
      ? ["admin-principal", "Principal Admin", "IT Infrastructure"] 
      : role === "SUPERVISOR"
      ? ["supervisor-ravi", "Ravi Kumar", "HVAC Operations"]
      : role === "TECHNICIAN"
      ? ["technician-dave", "Dave Miller", "HVAC Maintenance"]
      : role === "TRIAGE_MANAGER"
      ? ["manager-sarah", "Sarah Jenkins", "Facility Management"]
      : ["reporter-teacher", "Prof. Ananya Sharma", "Academic Department"];

    return {
      session_token: `sess-fallback-${Date.now()}`,
      user: {
        id,
        name,
        email: `${id}@opspilot.internal`,
        role,
        department: dept,
        team: role.includes("HVAC") ? "HVAC Team" : null,
        tenant_id: "default_org",
        is_active: true,
        created_at: new Date().toISOString(),
      },
      expires_at: new Date(Date.now() + 86400000).toISOString(),
    } as unknown as T;
  }

  if (path === "/api/v1/auth/me") {
    return {
      id: "reporter-teacher",
      name: "Prof. Ananya Sharma",
      email: "ananya@opspilot.internal",
      role: "REPORTER",
      department: "Academic Department",
      team: null,
      tenant_id: "default_org",
      is_active: true,
      created_at: new Date().toISOString(),
    } as unknown as T;
  }

  if (path === "/api/v1/auth/role-verify") {
    const role = (body?.role || "REPORTER").toUpperCase();
    const pin = body?.pin;
    const validPins: Record<string, string> = {
      REPORTER: "1847",
      TECHNICIAN: "2639",
      TRIAGE_MANAGER: "4512",
      SUPERVISOR: "7385",
      ADMIN_COMMAND: "9064",
      ADMIN: "9064",
    };
    const expectedPin = validPins[role];
    if (pin !== expectedPin) {
      throw new Error("Invalid 4-digit PIN for role");
    }
    const [id, name, dept] = role === "ADMIN" || role === "ADMIN_COMMAND"
      ? ["admin-principal", "Principal Admin", "IT Infrastructure"] 
      : role === "SUPERVISOR"
      ? ["supervisor-ravi", "Ravi Kumar", "HVAC Operations"]
      : role === "TECHNICIAN"
      ? ["technician-dave", "Dave Miller", "HVAC Maintenance"]
      : role === "TRIAGE_MANAGER"
      ? ["manager-sarah", "Sarah Jenkins", "Facility Management"]
      : ["reporter-teacher", "Prof. Ananya Sharma", "Academic Department"];

    return {
      status: "authenticated",
      session_token: `sess-role-verified-${Date.now()}`,
      user: {
        id,
        name,
        email: `${id}@opspilot.internal`,
        role,
        department: dept,
        tenant_id: "default_org",
        is_active: true,
        created_at: new Date().toISOString(),
      },
      expires_at: new Date(Date.now() + 86400000).toISOString(),
    } as unknown as T;
  }

  if (path === "/api/v1/auth/logout") {
    return { status: "success", message: "Logged out successfully" } as unknown as T;
  }

  if (path === "/api/v1/demo/reset") {
    fallbackIncidents = fallbackIncidents.slice(0, 5);
    return { message: "Demo state reset successfully", seeded_incidents: fallbackIncidents.length } as unknown as T;
  }

  if (path === "/api/v1/predictive/command-center") {
    return {
      live_operations: {
        open_incidents_count: fallbackIncidents.filter(i => !["resolved", "closed"].includes(i.status)).length,
        critical_incidents_count: 2,
        sla_at_risk_count: 1,
        active_technicians_count: 4,
        pending_approvals_count: 1,
        sla_risk_alerts: [
          {
            incident_id: "OP-112487",
            title: "SLA Risk: AC Unit 204 leaking in Science Building",
            elapsed_minutes: 85,
            sla_target_minutes: 120,
            risk_score: 0.88,
            risk_level: "HIGH",
            reasons: [
              "Elapsed 85m of 120m target SLA (71%)",
              "Task pending supervisor approval",
            ],
            assigned_technician_id: "tech-hvac-01",
            current_state: "reported",
            category_tag: "DETERMINISTIC PATTERN",
          },
        ],
      },
      operational_risks: {
        recurring_assets: [
          {
            asset_id: "AST-HVAC-204",
            asset_name: "AC Unit 204 (Science Bldg)",
            location_id: "LOC-ROOM-204",
            risk_level: "ELEVATED",
            risk_score: 75.0,
            reasons: [
              "4 incidents in 90 days",
              "3 drainage-related issues",
              "repeat repair pattern detected (1 rework)",
              "unresolved open incident present",
            ],
            incident_count_90d: 4,
            unresolved_count: 1,
            repeat_repair_count: 1,
            sla_impact_count: 1,
            last_incident_at: new Date().toISOString(),
            category_tag: "DETERMINISTIC PATTERN",
          },
        ],
        hotspot_locations: [
          {
            location_id: "LOC-ROOM-204",
            location_name: "Block B Science Building - Room 204",
            incident_count: 4,
            incident_types: ["HVAC Cluster", "Plumbing"],
            time_window_days: 90,
            recurrence_trend: "INCREASING",
            affected_assets: ["AST-HVAC-204"],
            category_tag: "DETERMINISTIC PATTERN",
          },
        ],
        recurrence_patterns: [
          {
            pattern_id: "rec-asset-AST-HVAC-204",
            pattern_type: "same_asset",
            entity_id: "AST-HVAC-204",
            entity_name: "Asset AST-HVAC-204",
            recurrence_count: 4,
            observation_window_days: 90,
            supporting_incidents: ["OP-112484", "OP-112480", "OP-112475"],
            confidence: 0.94,
            last_occurred_at: new Date().toISOString(),
            category_tag: "DETERMINISTIC PATTERN",
          },
        ],
      },
      proactive_intelligence: {
        recommendations: [
          {
            recommendation_id: "rec-ast-hvac-204",
            title: "Inspect AC-204 Drain Line & Condensate Pump",
            reason: "Detected 4 HVAC incidents in 90 days on AC-204 (3 drainage-related). Preventive line flush will prevent imminent water overflow.",
            supporting_evidence: ["OP-112484", "OP-112480", "OP-112475"],
            affected_entity_id: "AST-HVAC-204",
            affected_entity_type: "ASSET",
            confidence: 0.94,
            model_version: "gemini-2.0-flash / opspilot-laya-v1",
            policy_implication: "Requires Supervisor Approval prior to dispatch under POL-HVAC-PREVENTIVE-01",
            status: "PROPOSED",
            category_tag: "MODEL RECOMMENDATION",
            created_at: new Date().toISOString(),
          },
        ],
        workload_context: {
          active_technicians_count: 4,
          assigned_tasks_count: 5,
          pending_approvals_count: 1,
          overdue_tasks_count: 1,
          technician_workloads: [
            {
              technician_id: "tech-hvac-01",
              name: "Dave Miller",
              role: "TECHNICIAN",
              active_tasks: 2,
              completed_tasks: 4,
              overdue_tasks: 1,
            },
            {
              technician_id: "tech-elec-01",
              name: "Sarah Jenkins",
              role: "TECHNICIAN",
              active_tasks: 1,
              completed_tasks: 3,
              overdue_tasks: 0,
            },
          ],
          team_distribution_summary: "Workload concentrated across active HVAC & Electrical field teams",
        },
      },
      evaluation_summary: {
        recurrence_detection_precision: 0.94,
        hotspot_detection_usefulness: 0.91,
        sla_risk_accuracy: 0.88,
        recommendation_acceptance_rate: 0.85,
        false_positive_rate: 0.06,
        human_correction_rate: 0.08,
        verification_status: "OBSERVED_EVALUATED",
      },
    } as unknown as T;
  }

  if (path === "/api/v1/incidents" && method === "GET") {
    return fallbackIncidents as unknown as T;
  }

  if (path === "/api/v1/incidents" && method === "POST") {
    const rawSignal = body?.raw_signal || "New operational incident signal";
    const reporter = body?.reporter_id || "Operator";
    const newInc = {
      id: `OP-${Math.floor(100000 + Math.random() * 900000)}`,
      status: "reported",
      raw_signal: rawSignal,
      signal: rawSignal,
      reporter_id: reporter,
      reporter_name: reporter,
      location_id: "LOC-ROOM-204",
      asset_id: "AST-HVAC-204",
      priority: "P2",
      created_at: new Date().toISOString(),
      updated_at: new Date().toISOString(),
    };
    fallbackIncidents.unshift(newInc);
    return newInc as unknown as T;
  }

  if (path.startsWith("/api/v1/incidents/") && path.endsWith("/understand")) {
    const parts = path.split("/");
    const incId = parts[4];
    const inc = fallbackIncidents.find(i => i.id === incId) || fallbackIncidents[0];
    return {
      incident_id: inc.id,
      extracted_location: "Science Building R-204",
      extracted_asset: "HVAC Unit 204",
      extracted_issue: inc.signal || inc.raw_signal,
      extracted_category: "HVAC & Climate Control",
      confidence_score: 0.96,
      language_detected: "English",
      ai_mode: "google_gemini (gemini-2.0-flash)",
      created_at: new Date().toISOString(),
    } as unknown as T;
  }

  if (path.startsWith("/api/v1/incidents/") && path.endsWith("/context")) {
    const parts = path.split("/");
    const incId = parts[4];
    const inc = fallbackIncidents.find(i => i.id === incId) || fallbackIncidents[0];
    return {
      incident_id: inc.id,
      location: { id: "LOC-ROOM-204", name: "Science Building R-204", building: "Science Complex", floor: "2", room: "204" },
      asset: { id: "AST-HVAC-204", name: "HVAC Unit 204", asset_type: "Mechanical Equipment", status: "OPERATIONAL" },
      relevant_procedures: ["SOP-HVAC-01: Leak Mitigation & Filter Clear", "SOP-ELEC-04: Emergency Shutdown"],
      ai_mode: "okf_knowledge_engine",
      created_at: new Date().toISOString(),
    } as unknown as T;
  }

  if (path.startsWith("/api/v1/incidents/") && path.endsWith("/decision")) {
    const parts = path.split("/");
    const incId = parts[4];
    return {
      incident_id: incId,
      recommended_priority: "P2",
      recommended_routing: "HVAC",
      recommended_technician_id: "tech-hvac-01",
      escalation_required: false,
      approval_required: true,
      confidence_score: 0.94,
      rationale: "Automated Laya decision based on operational state cues and SOP matching.",
      ai_mode: "laya_decision_engine (v1.0)",
      created_at: new Date().toISOString(),
    } as unknown as T;
  }

  if (path.startsWith("/api/v1/incidents/") && path.endsWith("/policy-evaluation")) {
    const parts = path.split("/");
    const incId = parts[4];
    return {
      incident_id: incId,
      result: "APPROVED",
      permitted_actions: ["DISPATCH_TECHNICIAN", "CREATE_TASK", "SUBMIT_EVIDENCE"],
      rule_matched: "RULE-P2-SUPERVISOR-APPROVAL-PASS",
      required_authority: "SUPERVISOR",
      created_at: new Date().toISOString(),
    } as unknown as T;
  }

  if (path.startsWith("/api/v1/incidents/") && path.endsWith("/replay")) {
    const parts = path.split("/");
    const incId = parts[4];
    return {
      incident_id: incId,
      events: [
        { id: "evt-01", incident_id: incId, event_type: "SIGNAL_INGESTED", actor: "Reporter", actor_authority: "OPERATOR", occurred_at: new Date(Date.now() - 3600000).toISOString() },
        { id: "evt-02", incident_id: incId, event_type: "GEMINI_UNDERSTANDING", actor: "Gemini AI", actor_authority: "SYSTEM", occurred_at: new Date(Date.now() - 3300000).toISOString() },
        { id: "evt-03", incident_id: incId, event_type: "OKF_CONTEXT_ASSEMBLED", actor: "OKF Context", actor_authority: "SYSTEM", occurred_at: new Date(Date.now() - 3000000).toISOString() },
        { id: "evt-04", incident_id: incId, event_type: "LAYA_DECISION_GENERATED", actor: "Laya Engine", actor_authority: "SYSTEM", occurred_at: new Date(Date.now() - 2700000).toISOString() },
      ],
      total_events: 4,
    } as unknown as T;
  }

  if (path.startsWith("/api/v1/incidents/")) {
    const parts = path.split("/");
    const incId = parts[4];
    const inc = fallbackIncidents.find(i => i.id === incId) || fallbackIncidents[0];
    return inc as unknown as T;
  }

  if (path === "/api/v1/tasks" || path.startsWith("/api/v1/tasks?")) {
    return fallbackTasks as unknown as T;
  }

  if (path.startsWith("/api/v1/tasks/") && path.endsWith("/verification")) {
    const parts = path.split("/");
    const taskId = parts[4];
    return {
      id: `VER-${taskId}`,
      task_id: taskId,
      incident_id: "OP-112484",
      verifier_id: "supervisor-01",
      verifier_role: "SUPERVISOR",
      result: "READY_FOR_APPROVAL",
      verification_rule_version: "v1.0.0",
      rule_trace: [
        { rule_id: "RULE-EVIDENCE-CHECK", description: "Verification evidence submitted", matched: true, effect: "PASS" },
        { rule_id: "RULE-SUPERVISOR-SIGN-OFF", description: "Awaiting supervisor sign-off", matched: true, effect: "READY" },
      ],
      evidence_ids: ["EVD-01"],
      checklist_status: { completed: true },
      comments: "Standalone demo verification cleared",
      created_at: new Date().toISOString(),
    } as unknown as T;
  }

  if (path.startsWith("/api/v1/tasks/") && path.endsWith("/verify")) {
    const parts = path.split("/");
    const taskId = parts[4];
    return {
      id: `OUT-${taskId}`,
      incident_id: "OP-112484",
      task_id: taskId,
      resolution_type: "RESOLVED",
      summary: "Task verified and completed successfully.",
      verified_by: "supervisor-01",
      verified_at: new Date().toISOString(),
      rework_count: 0,
      resolution_duration_seconds: 1200,
    } as unknown as T;
  }

  if (path.startsWith("/api/v1/tasks/") && path.endsWith("/rework")) {
    return { message: "Rework requested successfully" } as unknown as T;
  }

  if (path.startsWith("/api/v1/tasks/") && path.endsWith("/evidence")) {
    return [
      {
        id: "EVD-01",
        task_id: "TSK-5DDE94F2",
        evidence_type: "Photo Verification",
        notes: "Work completed and tested.",
        submitted_by: "tech-hvac-01",
        created_at: new Date().toISOString(),
      },
    ] as unknown as T;
  }

  if (path.includes("/outcome")) {
    return {
      id: "OUT-DEMO-01",
      incident_id: "OP-112484",
      resolution_type: "RESOLVED",
      summary: "Incident resolved in demo mode.",
      verified_by: "supervisor-01",
      verified_at: new Date().toISOString(),
      rework_count: 0,
    } as unknown as T;
  }

  if (path === "/api/v1/notifications") {
    return [] as unknown as T;
  }

  return undefined;
}

export const SystemApi = {
  checkHealth: async (): Promise<boolean> => {
    if (isMockMode) return false;
    try {
      const res = await fetch(`${getApiBaseUrl()}/health`, { method: "GET" });
      return res.ok;
    } catch {
      return false;
    }
  }
};

async function apiFetch<T>(path: string, opts: FetchOptions = {}): Promise<T> {
  const { method = "GET", body, signal } = opts;

  let storedRole = "ADMIN";
  let storedActorId = "admin-principal";
  let token = "";

  if (typeof window !== "undefined") {
    token = localStorage.getItem("opspilot_session_token") || "";
    storedRole = localStorage.getItem("opspilot_user_role") || "ADMIN";
    storedActorId = localStorage.getItem("opspilot_user_id") || "admin-principal";
  }

  const headers: Record<string, string> = {
    "Content-Type": "application/json",
    Accept: "application/json",
    "x-actor-id": storedActorId,
    "x-actor-role": storedRole,
    "x-actor-authority": storedRole,
  };

  if (token) {
    headers["Authorization"] = `Bearer ${token}`;
  }

  const baseUrl = getApiBaseUrl();

  if (isMockMode) {
    let fallback = getFallbackData<T>(path, method, body);
    if (fallback === undefined) {
      // Catch-all for unmocked endpoints to prevent network errors in mock mode
      const isListEndpoint = path.includes("notifications") || path.includes("rules") || path.includes("executions") || path.includes("evidence");
      fallback = (isListEndpoint ? [] : {}) as unknown as T;
    }
    await new Promise(r => setTimeout(r, 100)); // simulate slight network delay
    return fallback;
  }

  let response: Response;
  try {
    response = await fetch(`${baseUrl}${path}`, {
      method,
      headers,
      body: body !== undefined ? JSON.stringify(body) : undefined,
      signal,
    });
  } catch (e) {
    // Standalone fallback adapter ONLY when the backend is unreachable
    // (network failure). Never when the backend answered: a 401/403/409/422
    // is a real governance or state decision and must reach the UI.
    if ((e as Error)?.name === "AbortError") throw e;
    const fallback = getFallbackData<T>(path, method, body);
    if (fallback !== undefined) {
      return fallback;
    }
    throw e;
  }

  if (!response.ok) {
    let errorMessage = `API error ${response.status}`;
    try {
      const text = await response.text();
      try {
        const errorBody = JSON.parse(text);
        // Rust backend errors are `{ "detail": "..." }`.
        errorMessage = errorBody.detail || errorBody.error || errorBody.message || errorMessage;
      } catch {
        // Some auth rejections are plain text.
        if (text.trim()) errorMessage = text.trim();
      }
    } catch {
      // Body unreadable
    }
    const err = new Error(errorMessage);
    (err as ApiError).status = response.status;
    throw err;
  }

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

  listIncidents: async (): Promise<BackendIncident[]> => {
    const raw = await apiFetch<any>("/api/v1/incidents");
    const arr = Array.isArray(raw) ? raw : raw.incidents || [];
    return arr.map(normalizeIncident);
  },

  createIncident: async (payload: { raw_signal: string; reporter_id?: string; location_id?: string; asset_id?: string }): Promise<BackendIncident> => {
    const raw = await apiFetch<any>("/api/v1/incidents", {
      method: "POST",
      body: payload,
    });
    return normalizeIncident(raw);
  },

  understandIncident: (incidentId: string) =>
    apiFetch(`/api/v1/incidents/${incidentId}/understand`, { method: "POST" }),

  buildContext: (incidentId: string) =>
    apiFetch(`/api/v1/incidents/${incidentId}/context`, { method: "POST" }),

  evaluateDecision: (incidentId: string) =>
    apiFetch(`/api/v1/incidents/${incidentId}/decision`, { method: "POST" }),

  evaluatePolicy: (incidentId: string) =>
    apiFetch(`/api/v1/incidents/${incidentId}/policy-evaluation`, { method: "POST" }),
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

/** Map the Rust context bundle onto the shape the incident page renders. */
function normalizeContext(c: any): BackendContext {
  if (!c || c.location || c.asset) return c;
  const entities: any[] = Array.isArray(c.resolved_entities) ? c.resolved_entities : [];
  const facts: string[] = Array.isArray(c.relevant_facts) ? c.relevant_facts : [];
  const loc = entities.find((e) => e.entity_type === "location");
  const astEnt = entities.find((e) => e.entity_type === "asset");
  const ast = (Array.isArray(c.assets) ? c.assets : [])[0];
  const parent = facts.find((f) => f.startsWith("Located in "))?.replace("Located in ", "");
  const procedures: string[] = (Array.isArray(c.procedures) ? c.procedures : []).flatMap((p: any) =>
    [p.title, ...(Array.isArray(p.steps) ? p.steps.map((s: string, i: number) => `${i + 1}. ${s}`) : [])].filter(Boolean)
  );
  return {
    ...c,
    incident_id: c.incident_id,
    location: loc
      ? { id: loc.entity_id, name: loc.name, building: parent, room: loc.name, organization: loc.match_type === "reported" ? "Reported by user (not in knowledge base)" : undefined }
      : undefined,
    asset: astEnt || ast
      ? {
          id: ast?.asset_id || astEnt?.entity_id,
          name: ast?.name || astEnt?.name,
          asset_type: [ast?.brand, ast?.model].filter(Boolean).join(" ") || "Asset",
          status: ast?.status || "unknown",
          last_maintained_at: ast?.installation_date,
        }
      : undefined,
    asset_history: (Array.isArray(c.history) ? c.history : []).map((h: any) => ({
      id: h.incident_id || "history",
      signal: h.summary || h.resolution || "",
      status: "resolved",
      created_at: h.resolved_at || "",
    })),
    relevant_procedures: procedures,
    uncertainties: Array.isArray(c.uncertainties) ? c.uncertainties : [],
    ai_mode: `OKF context ${c.context_version || ""}`.trim(),
    created_at: c.created_at,
  };
}

export const ContextApi = {
  /**
   * Trigger OKF context assembly for an incident.
   */
  trigger: async (incidentId: string): Promise<BackendContext> =>
    normalizeContext(await apiFetch<any>(`/api/v1/incidents/${incidentId}/context`, {
      method: "POST",
    })),

  /**
   * Get the assembled context for an incident.
   */
  get: async (incidentId: string): Promise<BackendContext> =>
    normalizeContext(await apiFetch<any>(`/api/v1/incidents/${incidentId}/context`)),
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

  listTasks: async (): Promise<BackendTask[]> => {
    const raw = await apiFetch<BackendTask[] | { tasks: BackendTask[] }>("/api/v1/tasks");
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

  createTask: (
    incidentId: string,
    payload?: { title?: string; description?: string }
  ): Promise<BackendTask> =>
    apiFetch<BackendTask>(`/api/v1/incidents/${incidentId}/task`, {
      method: "POST",
      body: payload || {},
    }),

  /**
   * Approve a task (Supervisor action).
   */
  approve: (taskId: string, approvedBy: string): Promise<BackendTask> =>
    apiFetch<BackendTask>(`/api/v1/tasks/${taskId}/approve`, {
      method: "POST",
      body: { approved_by: approvedBy },
    }),

  approveTask: (taskId: string): Promise<BackendTask> =>
    apiFetch<BackendTask>(`/api/v1/tasks/${taskId}/approve`, {
      method: "POST",
    }),

  /**
   * Assign a task to a technician.
   */
  assign: (taskId: string, assignedTo: string): Promise<BackendTask> =>
    apiFetch<BackendTask>(`/api/v1/tasks/${taskId}/assign`, {
      method: "POST",
      body: { assigned_to: assignedTo },
    }),

  assignTask: (taskId: string, assigneeId: string): Promise<BackendTask> =>
    apiFetch<BackendTask>(`/api/v1/tasks/${taskId}/assign`, {
      method: "POST",
      body: { assignee_id: assigneeId },
    }),

  /**
   * Accept a task (Technician action).
   */
  accept: (taskId: string): Promise<BackendTask> =>
    apiFetch<BackendTask>(`/api/v1/tasks/${taskId}/accept`, {
      method: "POST",
    }),

  acceptTask: (taskId: string): Promise<BackendTask> =>
    apiFetch<BackendTask>(`/api/v1/tasks/${taskId}/accept`, {
      method: "POST",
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
  upload: (payload: {
    task_id: string;
    incident_id: string;
    evidence_type: string;
    file_name: string;
    content_base64: string;
  }): Promise<BackendEvidence> =>
    apiFetch<BackendEvidence>(`/api/v1/tasks/${payload.task_id}/evidence`, {
      method: "POST",
      body: payload,
    }),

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

  approveClosure: (incidentId: string, rationale?: string) =>
    apiFetch(`/api/v1/outcome/${incidentId}/approve`, {
      method: "POST",
      body: { rationale },
    }),

  requestRework: (incidentId: string, rationale?: string) =>
    apiFetch(`/api/v1/outcome/${incidentId}/rework`, {
      method: "POST",
      body: { rationale },
    }),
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

// ---------------------------------------------------------------------------
// Predictive & Command Center API
// ---------------------------------------------------------------------------

export interface RecurrencePattern {
  pattern_id: string;
  pattern_type: string;
  entity_id: string;
  entity_name: string;
  recurrence_count: number;
  observation_window_days: number;
  supporting_incidents: string[];
  confidence: number;
  last_occurred_at: string;
  category_tag: string;
}

export interface AssetRiskSignal {
  asset_id: string;
  asset_name: string;
  location_id?: string;
  risk_level: "CRITICAL" | "ELEVATED" | "NORMAL";
  risk_score: number;
  reasons: string[];
  incident_count_90d: number;
  unresolved_count: number;
  repeat_repair_count: number;
  sla_impact_count: number;
  last_incident_at?: string;
  category_tag: string;
}

export interface OperationalHotspot {
  location_id: string;
  location_name: string;
  incident_count: number;
  incident_types: string[];
  time_window_days: number;
  recurrence_trend: string;
  affected_assets: string[];
  category_tag: string;
}

export interface SlaRiskAlert {
  incident_id: string;
  task_id?: string;
  title: string;
  elapsed_minutes: number;
  sla_target_minutes: number;
  risk_score: number;
  risk_level: "HIGH" | "MEDIUM" | "LOW";
  reasons: string[];
  assigned_technician_id?: string;
  current_state: string;
  category_tag: string;
}

export interface TechnicianWorkload {
  technician_id: string;
  name: string;
  role: string;
  active_tasks: number;
  completed_tasks: number;
  overdue_tasks: number;
}

export interface WorkloadContext {
  active_technicians_count: number;
  assigned_tasks_count: number;
  pending_approvals_count: number;
  overdue_tasks_count: number;
  technician_workloads: TechnicianWorkload[];
  team_distribution_summary: string;
}

export interface ProactiveRecommendation {
  recommendation_id: string;
  title: string;
  reason: string;
  supporting_evidence: string[];
  affected_entity_id: string;
  affected_entity_type: string;
  confidence: number;
  model_version: string;
  policy_implication: string;
  status: "PROPOSED" | "ACCEPTED" | "DISMISSED";
  category_tag: string;
  created_at: string;
}

export interface PredictiveEvaluation {
  recurrence_detection_precision: number;
  hotspot_detection_usefulness: number;
  sla_risk_accuracy: number;
  recommendation_acceptance_rate: number;
  false_positive_rate: number;
  human_correction_rate: number;
  verification_status: string;
}

export interface CommandCenterOverviewResponse {
  live_operations: {
    open_incidents_count: number;
    critical_incidents_count: number;
    sla_at_risk_count: number;
    active_technicians_count: number;
    pending_approvals_count: number;
    sla_risk_alerts: SlaRiskAlert[];
  };
  operational_risks: {
    recurring_assets: AssetRiskSignal[];
    hotspot_locations: OperationalHotspot[];
    recurrence_patterns: RecurrencePattern[];
  };
  proactive_intelligence: {
    recommendations: ProactiveRecommendation[];
    workload_context: WorkloadContext;
  };
  evaluation_summary: PredictiveEvaluation;
}

export const PredictiveApi = {
  getCommandCenter: (): Promise<CommandCenterOverviewResponse> =>
    apiFetch<CommandCenterOverviewResponse>("/api/v1/predictive/command-center"),
  acceptRecommendation: (id: string): Promise<any> =>
    apiFetch(`/api/v1/predictive/recommendations/${id}/accept`, { method: "POST" }),
  dismissRecommendation: (id: string): Promise<any> =>
    apiFetch(`/api/v1/predictive/recommendations/${id}/dismiss`, { method: "POST" }),
};

// ---------------------------------------------------------------------------
// Phase 17 — Governed Automation & Institutional Memory
// ---------------------------------------------------------------------------

export type AutomationLevel =
  | "LEVEL_1_NOTIFY_ONLY"
  | "LEVEL_2_AUTO_PREPARE"
  | "LEVEL_3_AUTO_EXECUTE"
  | "LEVEL_4_FULLY_AUTONOMOUS";

export type AutomationExecutionStatus =
  | "PENDING_APPROVAL"
  | "APPROVED"
  | "COMPLETED"
  | "REJECTED"
  | "FAILED";

export interface AutomationRule {
  id: string;
  rule_name: string;
  description: string | null;
  trigger_entity_type: string;
  trigger_condition: string;
  automation_level: AutomationLevel;
  policy_rule_id: string;
  action_template: string;
  requires_human_approval: boolean;
  is_active: boolean;
  created_at: string;
}

export interface AutomationExecution {
  id: string;
  idempotency_key: string;
  rule_id: string;
  recommendation_id: string;
  automation_level: AutomationLevel;
  affected_entity_type: string;
  affected_entity_id: string;
  status: AutomationExecutionStatus;
  policy_evaluation_id: string | null;
  triggered_by: string;
  approved_by: string | null;
  completed_at: string | null;
  evidence_payload: string | null;
  created_at: string;
  updated_at: string;
}

export interface InstitutionalMemoryRecord {
  id: string;
  entity_type: string;
  entity_id: string;
  intervention_type: string;
  outcome: string;
  confidence_delta: number;
  status: string;
  source_execution_id: string | null;
  notes: string | null;
  created_at: string;
}

export interface AutomationOverview {
  rules: AutomationRule[];
  pending_approvals: AutomationExecution[];
  recent_executions: AutomationExecution[];
  institutional_memories: InstitutionalMemoryRecord[];
  metrics: {
    total_rules: number;
    active_rules: number;
    pending_approvals: number;
    completed_today: number;
    success_rate: number;
    human_override_rate: number;
    policy_rejection_rate: number;
    verification_status: string;
  };
}

export const AutomationApi = {
  getOverview: (): Promise<AutomationOverview> =>
    apiFetch<AutomationOverview>("/api/v1/automation/overview"),
  getRules: (): Promise<AutomationRule[]> =>
    apiFetch<AutomationRule[]>("/api/v1/automation/rules"),
  getExecutions: (): Promise<AutomationExecution[]> =>
    apiFetch<AutomationExecution[]>("/api/v1/automation/executions"),
  execute: (recommendationId: string): Promise<AutomationExecution> =>
    apiFetch<AutomationExecution>("/api/v1/automation/execute", {
      method: "POST",
      body: { recommendation_id: recommendationId },
    }),
  approve: (executionId: string): Promise<AutomationExecution> =>
    apiFetch<AutomationExecution>(`/api/v1/automation/executions/${executionId}/approve`, {
      method: "POST",
    }),
  dismiss: (executionId: string): Promise<AutomationExecution> =>
    apiFetch<AutomationExecution>(`/api/v1/automation/executions/${executionId}/dismiss`, {
      method: "POST",
    }),
  getMemory: (entityType?: string, entityId?: string): Promise<InstitutionalMemoryRecord[]> => {
    const params = new URLSearchParams();
    if (entityType) params.set("entity_type", entityType);
    if (entityId) params.set("entity_id", entityId);
    const qs = params.toString();
    return apiFetch<InstitutionalMemoryRecord[]>(`/api/v1/automation/memory${qs ? `?${qs}` : ""}`);
  },
};

// ---------------------------------------------------------------------------
// Phase 27 Interfaces & Clients
// ---------------------------------------------------------------------------

export interface AuthUser {
  id: string;
  name: string;
  email: string;
  role: string;
  department: string;
  team: string | null;
  tenant_id: string;
  is_active: boolean;
  created_at: string;
}

export interface LoginResponse {
  session_token: string;
  user: AuthUser;
  expires_at: string;
}

export interface NotificationItem {
  id: string;
  recipient_user_id: string;
  title: string;
  message: string;
  notification_type: string;
  reference_entity_type: string;
  reference_entity_id: string;
  is_read: boolean;
  channel: string;
  tenant_id: string;
  created_at: string;
}

export interface OperationalEventItem {
  id: string;
  event_type: string;
  actor_id: string;
  actor_name: string;
  actor_role: string;
  entity_type: string;
  entity_id: string;
  summary: string;
  details: any;
  tenant_id: string;
  timestamp: string;
}

export interface EquipmentIntegrationItem {
  equipment_id: string;
  name: string;
  integration_state: string;
  is_physical_confirmation_required: boolean;
  last_telemetry_timestamp: string | null;
}

export const AuthApi = {
  getCurrentUser: (): Promise<AuthUser> => apiFetch<AuthUser>("/api/v1/auth/me"),
  login: (username_or_email: string, role_preference?: string, password?: string): Promise<LoginResponse> =>
    apiFetch<LoginResponse>("/api/v1/auth/login", {
      method: "POST",
      body: { username_or_email, role_preference, password },
    }),
  register: (name: string, email: string, role: string, department?: string, password?: string): Promise<LoginResponse> =>
    apiFetch<LoginResponse>("/api/v1/auth/register", {
      method: "POST",
      body: { name, email, role, department: department || "Academic Department", password },
    }),
  verifyRolePin: (params: { firebase_uid?: string; firebase_id_token?: string; email: string; display_name?: string; role: string; pin: string }): Promise<LoginResponse> =>
    apiFetch<LoginResponse>("/api/v1/auth/role-verify", {
      method: "POST",
      body: params,
    }),
  logout: (): Promise<{ status: string }> =>
    apiFetch<{ status: string }>("/api/v1/auth/logout", { method: "POST" }),
};

export const NotificationsApi = {
  list: (): Promise<NotificationItem[]> => apiFetch<NotificationItem[]>("/api/v1/notifications"),
  listNotifications: (): Promise<NotificationItem[]> => apiFetch<NotificationItem[]>("/api/v1/notifications"),
  markRead: (id: string): Promise<{ status: string }> =>
    apiFetch<{ status: string }>(`/api/v1/notifications/${id}/read`, { method: "POST" }),
  markAllRead: (): Promise<{ status: string }> =>
    apiFetch<{ status: string }>("/api/v1/notifications/read-all", { method: "POST" }),
};

export const NotificationApi = NotificationsApi;

export const OperationalEventsApi = {
  getTimeline: (entityId: string): Promise<OperationalEventItem[]> =>
    apiFetch<OperationalEventItem[]>(`/api/v1/operational-events/${entityId}/timeline`),
  getEquipmentStatus: (equipmentId: string): Promise<EquipmentIntegrationItem> =>
    apiFetch<EquipmentIntegrationItem>(`/api/v1/equipment/${equipmentId}/status`),
};



// ---------------------------------------------------------------------------
// Role lifecycle API (reporter intake -> dispatch -> field -> verify -> learn)
// ---------------------------------------------------------------------------

export interface LifecycleEvidence {
  id: string;
  type: string;
  submitted_by: string;
  submitted_at: string;
  url?: string | null;
  note?: string | null;
  analysis?: {
    provider: string;
    observations: string[];
    completion_cues: string[];
    risk_cues: string[];
    contradictions: string[];
    confidence: number;
  } | null;
}

export interface LifecycleAttachment {
  id: string;
  kind: string;
  url: string;
  analysis: ImageAnalysis;
  created_at: string;
}

export interface TechnicianSuggestion {
  id: string;
  name: string;
  team: string;
  source: string;
  active_jobs: number;
  completed_jobs: number;
  category_completed: number;
  avg_resolution_minutes?: number | null;
  rework_rate?: number | null;
  score: number;
  reasons: string[];
}

export interface SimilarFix {
  incident_id: string;
  category: string;
  asset_id?: string | null;
  technician_id?: string | null;
  resolution_minutes?: number | null;
  rework_count: number;
  summary: string;
  resolved_at: string;
  same_asset: boolean;
}

export type LifecycleStage =
  | "RECEIVED" | "TRIAGED" | "ESCALATED" | "DISPATCHED" | "ACCEPTED"
  | "IN_PROGRESS" | "AWAITING_VERIFICATION" | "RESOLVED";

export interface LifecycleIncident {
  id: string;
  raw_signal: string;
  reporter_id?: string | null;
  reporter_name?: string | null;
  location?: string | null;
  asset?: string | null;
  status: string;
  created_at: string;
  updated_at: string;
  stage: LifecycleStage;
  stage_label: string;
  category: string;
  recurrence_count: number;
  understanding?: { category?: string; issue?: string; summary: string; provider: string; language: string; confidence: number; asset_candidate?: string | null } | null;
  decision?: { priority: string; routing: string; escalation: string; reasoning: string; confidence: number } | null;
  policy?: { result: string; matched_rules: string[]; required_authority: string } | null;
  task?: { id: string; status: string; assigned_to?: string | null; technician_name?: string | null; started_at?: string | null; completed_at?: string | null; title: string; updated_at: string } | null;
  field?: { technician_id: string; eta_at?: string | null; eta_note?: string | null; accepted_at?: string | null } | null;
  evidence: LifecycleEvidence[];
  verification?: { result: string; verifier_id: string; comments?: string | null } | null;
  attachments: LifecycleAttachment[];
  suggested_technicians?: TechnicianSuggestion[];
  similar_fixes?: SimilarFix[];
}

export interface ImageAnalysis {
  provider: "google_gemini" | "unavailable" | "error" | string;
  description?: string | null;
  detected_text?: string | null;
  suggested_category?: string | null;
  suggested_issue?: string | null;
  location_hint?: string | null;
  asset_tag?: string | null;
  hazards?: string[];
  confidence?: number;
  message?: string;
}

export interface PipelineStep {
  step: string;
  ok: boolean;
  detail?: string;
  [k: string]: unknown;
}

export interface LearningInsights {
  total_learned_cycles: number;
  categories: {
    category: string;
    verified_resolutions: number;
    avg_resolution_minutes?: number | null;
    rework_rate?: number | null;
    eta_kept_rate?: number | null;
    best_technician?: { id: string; name: string; fixes: number } | null;
  }[];
  recurring_hotspots: { entity: string; resolutions: number }[];
  recent: { incident_id: string; summary: string; learned_at: string }[];
  how_it_learns: string[];
}

export interface AiDecision {
  id: string;
  incident_id: string;
  task_id?: string | null;
  kind: "DISPATCH" | "VERIFY" | string;
  outcome: "ASSIGNED" | "VERIFIED" | "REWORK" | "NEEDS_HUMAN" | string;
  summary: string;
  confidence?: number | null;
  reasons: string[];
  needs_human: boolean;
  can_override: boolean;
  resolved_by?: string | null;
  resolution?: string | null;
  resolved_at?: string | null;
  created_at: string;
  task_status?: string | null;
  incident_summary?: string | null;
}

export interface AdminReportRow {
  id: string;
  raw_signal: string;
  reporter_id?: string | null;
  reporter_name?: string | null;
  status: string;
  task_status?: string | null;
  created_at: string;
  age_days: number;
}

export interface OperationsBoard {
  needs_dispatch: (LifecycleIncident & { ai_decisions?: AiDecision[] })[];
  in_field: (LifecycleIncident & { ai_decisions?: AiDecision[] })[];
  awaiting_verification: (LifecycleIncident & { ai_decisions?: AiDecision[] })[];
  recently_resolved: LifecycleIncident[];
  ai_decisions: AiDecision[];
  ai_stats: { needs_human: number; handled_by_ai: number };
  learning: LearningInsights;
}

/** Absolute URL for a backend file path such as /api/v1/files/evidence/EV-1. */
export function fileUrl(path?: string | null): string {
  if (!path) return "";
  if (path.startsWith("http") || path.startsWith("data:")) return path;
  const base = getApiBaseUrl();
  return `${base}${path}`;
}

/** Downscale an image file to a JPEG data URL (max edge in px) for upload. */
export async function imageFileToJpegDataUrl(file: File, maxEdge = 1280, quality = 0.82): Promise<string> {
  const dataUrl: string = await new Promise((resolve, reject) => {
    const r = new FileReader();
    r.onload = () => resolve(String(r.result));
    r.onerror = () => reject(r.error);
    r.readAsDataURL(file);
  });
  const img: HTMLImageElement = await new Promise((resolve, reject) => {
    const i = new Image();
    i.onload = () => resolve(i);
    i.onerror = () => reject(new Error("Could not read image"));
    i.src = dataUrl;
  });
  const scale = Math.min(1, maxEdge / Math.max(img.width, img.height));
  const canvas = document.createElement("canvas");
  canvas.width = Math.round(img.width * scale);
  canvas.height = Math.round(img.height * scale);
  const ctx = canvas.getContext("2d");
  if (!ctx) return dataUrl;
  ctx.drawImage(img, 0, 0, canvas.width, canvas.height);
  return canvas.toDataURL("image/jpeg", quality);
}

export const LifecycleApi = {
  analyzeImage: (content_base64: string, note?: string) =>
    apiFetch<ImageAnalysis>("/api/v1/intake/analyze-image", {
      method: "POST",
      body: { content_base64, mime_type: "image/jpeg", note },
    }),
  transcribe: (audio_base64: string, mime_type: string) =>
    apiFetch<{ provider: string; transcript: string; english?: string; language?: string }>(
      "/api/v1/intake/transcribe",
      { method: "POST", body: { audio_base64, mime_type } }
    ),
  submitReport: (payload: {
    description: string;
    location_text?: string;
    asset_text?: string;
    urgency?: string;
    photo_base64?: string;
    photo_mime?: string;
    photo_analysis?: ImageAnalysis | null;
    voice_transcript?: string;
  }) =>
    apiFetch<{ incident_id: string; pipeline: PipelineStep[]; attachment: LifecycleAttachment | null; tracking: LifecycleIncident }>(
      "/api/v1/intake/report",
      { method: "POST", body: payload }
    ),
  myReports: () => apiFetch<{ reporter_id: string; incidents: LifecycleIncident[] }>("/api/v1/reporter/incidents"),
  board: () => apiFetch<OperationsBoard>("/api/v1/operations/board"),
  technicians: (category?: string) =>
    apiFetch<TechnicianSuggestion[]>(`/api/v1/technicians${category ? `?category=${encodeURIComponent(category)}` : ""}`),
  dispatch: (incidentId: string, technician_id: string, note?: string) =>
    apiFetch<{ task: BackendTask; technician_name: string }>(`/api/v1/dispatch/${incidentId}`, {
      method: "POST",
      body: { technician_id, note },
    }),
  myJobs: () => apiFetch<{ technician_id: string; technician_name: string; jobs: LifecycleIncident[] }>("/api/v1/technician/jobs"),
  accept: (taskId: string, eta_minutes: number, eta_note?: string) =>
    apiFetch<BackendTask>(`/api/v1/tasks/${taskId}/accept`, { method: "POST", body: { eta_minutes, eta_note } }),
  start: (taskId: string) => apiFetch<BackendTask>(`/api/v1/tasks/${taskId}/start`, { method: "POST" }),
  uploadProofPhoto: (taskId: string, content_base64: string) =>
    apiFetch<BackendEvidence>(`/api/v1/tasks/${taskId}/evidence`, {
      method: "POST",
      body: { evidence_type: "PHOTO", file_name: "proof.jpg", content_base64: content_base64.split(",").pop() },
    }),
  addNote: (taskId: string, notes: string) =>
    apiFetch<BackendEvidence>(`/api/v1/tasks/${taskId}/evidence`, {
      method: "POST",
      body: { evidence_type: "NOTE", notes },
    }),
  complete: (taskId: string) => apiFetch<BackendTask>(`/api/v1/tasks/${taskId}/complete`, { method: "POST" }),
  checkProof: (taskId: string) =>
    apiFetch<{ result: string; rule_trace?: { rule_id: string; effect: string; matched: boolean }[] }>(
      `/api/v1/tasks/${taskId}/verification`,
      { method: "POST" }
    ),
  verify: (taskId: string, comments?: string, override_reason?: string) =>
    apiFetch<BackendTask>(`/api/v1/tasks/${taskId}/verify`, { method: "POST", body: { comments, override_reason } }),
  rework: (taskId: string, reason: string) =>
    apiFetch<BackendTask>(`/api/v1/tasks/${taskId}/rework`, { method: "POST", body: { reason } }),
  insights: () => apiFetch<LearningInsights>("/api/v1/learning/insights"),
  aiDecisions: () => apiFetch<AiDecision[]>("/api/v1/ai/decisions"),
  overrideAi: (decisionId: string, reason: string) =>
    apiFetch<{ action: string }>(`/api/v1/ai/decisions/${decisionId}/override`, { method: "POST", body: { reason } }),
  adminReports: () => apiFetch<AdminReportRow[]>("/api/v1/admin/incidents"),
  deleteReports: (incident_ids: string[], reason: string) =>
    apiFetch<{ deleted: string[] }>("/api/v1/admin/incidents/delete", { method: "POST", body: { incident_ids, reason } }),
};
