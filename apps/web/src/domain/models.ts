// FRONTEND CONTRACT GAP
// These types do not yet exist in shared packages/contracts/.
// They are defined here to establish a clean typed boundary until the FastAPI backend contracts are exposed.

export type IncidentStatus = 
  | "NEW"
  | "UNDERSTANDING"
  | "CONTEXTUALIZED"
  | "DECISION_PENDING"
  | "AWAITING_APPROVAL"
  | "ASSIGNED"
  | "IN_PROGRESS"
  | "AWAITING_VERIFICATION"
  | "RESOLVED"
  | "CLOSED"
  | "BLOCKED"
  | "REASSIGNED"
  | "REWORK_REQUIRED"
  | "ESCALATED";

export type Priority = "P1" | "P2" | "P3" | "P4";

export interface Location {
  id: string;
  organization: string;
  building: string;
  floor: string;
  room: string;
}

export interface Asset {
  id: string;
  name: string;
  type: string;
  status: "Operational" | "Degraded" | "Offline";
  lastMaintenance?: string;
}

export interface Person {
  id: string;
  name: string;
  role: "Reporter" | "Technician" | "Supervisor" | "System";
  status?: "Available" | "Busy" | "Offline";
}

export interface Team {
  id: string;
  name: string;
  openTasksCount?: number;
}

export interface PolicyResult {
  ruleMatched: string;
  requiresSupervisorApproval: boolean;
  message: string;
}

export interface Decision {
  recommendedPriority: Priority;
  recommendedTeamId: string;
  recommendedTechnicianId?: string;
  escalationRequired: boolean;
  approvalRequired: boolean;
  confidence: number;
  rationale: string;
  policyResult?: PolicyResult;
}

export interface IncidentEvent {
  id: string;
  timestamp: string;
  type: string;
  actor: {
    name: string;
    role: string;
  };
  description: string;
  metadata?: Record<string, any>;
}

export interface OperationalContext {
  location?: Location;
  asset?: Asset;
  assetHistory?: Array<{
    id: string;
    title: string;
    status: string;
    resolvedAgo: string;
  }>;
  relevantProcedures?: string[];
}

export interface ExtractedSignal {
  location?: string;
  asset?: string;
  issue?: string;
  category?: string;
  language?: string;
  confidence?: "High" | "Medium" | "Low";
}

export interface Evidence {
  id: string;
  type: "Photo" | "Video" | "Note" | "Voice";
  url?: string;
  text?: string;
  capturedAt: string;
  capturedBy: string;
}

export interface Task {
  id: string;
  incidentId: string;
  title: string;
  assigneeId?: string;
  teamId?: string;
  status: "Unassigned" | "Assigned" | "Accepted" | "In Progress" | "Completed" | "Blocked";
  evidence: Evidence[];
}

export interface Outcome {
  id: string;
  incidentId: string;
  taskId?: string;
  assetId?: string;
  locationId?: string;
  type: "RESOLVED" | "PARTIALLY_RESOLVED" | "NOT_RESOLVED";
  summary: string;
  verifiedBy: string;
  verifiedAt: string;
  evidenceReferences?: string[];
  resolutionAction?: string;
}

export interface Incident {
  id: string;
  status: IncidentStatus;
  priority?: Priority;
  reporterId: string;
  ownerId?: string;
  createdAt: string;
  
  // Signal Phase
  originalSignal: string;
  
  // Understanding Phase
  extractedSignal?: ExtractedSignal;
  
  // Context Phase
  context?: OperationalContext;
  
  // Decision Phase
  decision?: Decision;
  
  // Timeline
  events: IncidentEvent[];
  
  // Exec Phase
  taskId?: string;
}
