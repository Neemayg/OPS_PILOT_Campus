import { create } from "zustand";
import { persist } from "zustand/middleware";
import { Incident, Task, Person, Asset, Location, Team, ExtractedSignal, Decision, IncidentStatus, OperationalContext, Evidence, Outcome } from "./models";

// ==========================================
// CANONICAL MOCK DATA (Single Source of Truth)
// ==========================================

export const MOCK_LOCATION: Location = {
  id: "LOC-1",
  organization: "Demo University",
  building: "Block B",
  floor: "Floor 2",
  room: "Room 204",
};

export const MOCK_ASSET: Asset = {
  id: "AC-204",
  name: "AC-204",
  type: "Split AC",
  status: "Degraded",
  lastMaintenance: "18 days ago",
};

export const MOCK_PERSON_TECHNICIAN: Person = {
  id: "TECH-1",
  name: "Ravi Kumar",
  role: "Technician",
  status: "Available",
};

export const MOCK_PERSON_REPORTER: Person = {
  id: "REP-1",
  name: "Aisha Khan",
  role: "Reporter",
};

export const MOCK_PERSON_SUPERVISOR: Person = {
  id: "SUP-1",
  name: "Priya Sharma",
  role: "Supervisor",
};

export const MOCK_TEAM: Team = {
  id: "TEAM-HVAC",
  name: "HVAC Maintenance",
  openTasksCount: 3,
};

const createTimestamp = (minutesAgo: number) => {
  const d = new Date();
  d.setMinutes(d.getMinutes() - minutesAgo);
  return d.toISOString();
};

export const createDemoIncident = (): Incident => ({
  id: "OP-2048",
  status: "NEW",
  reporterId: MOCK_PERSON_REPORTER.id,
  createdAt: createTimestamp(0),
  originalSignal: "",
  events: [],
});

export const MOCK_EXTRACTED_SIGNAL: ExtractedSignal = {
  location: "Block B · Floor 2 · Room 204",
  asset: "AC-204",
  issue: "Water leakage",
  category: "HVAC",
  language: "Hindi / Hinglish",
  confidence: "High",
};

export const MOCK_CONTEXT: OperationalContext = {
  location: MOCK_LOCATION,
  asset: MOCK_ASSET,
  assetHistory: [
    { id: "OP-1932", title: "AC leaking in Room 204", status: "Resolved", resolvedAgo: "12 days ago" },
    { id: "OP-1780", title: "Drainage issue on AC-204", status: "Resolved", resolvedAgo: "41 days ago" },
  ],
  relevantProcedures: [
    "Inspect the indoor unit and drain line.",
    "Isolate power if water reaches electrical components.",
    "Check for recurring drainage blockage.",
    "Document repair and test the unit.",
  ],
};

export const MOCK_DECISION: Decision = {
  recommendedPriority: "P1",
  recommendedTeamId: MOCK_TEAM.id,
  recommendedTechnicianId: MOCK_PERSON_TECHNICIAN.id,
  escalationRequired: false,
  approvalRequired: true,
  confidence: 91,
  rationale: "Active water leakage from AC-204 in an occupied room. Similar asset history indicates a recurring drainage issue.",
  policyResult: {
    ruleMatched: "Occupied-room water leakage",
    requiresSupervisorApproval: true,
    message: "Occupied-room water leakage requires immediate assignment.",
  }
};

// ==========================================
// STORE INTERFACE (Adapter Interface conceptual match)
// ==========================================

interface OpsStore {
  // State
  incidents: Record<string, Incident>;
  tasks: Record<string, Task>;
  outcomes: Record<string, Outcome>;
  
  // Actions
  resetDemo: () => void;
  
  // Incident Lifecycle Actions
  reportIncident: (signal: string, reporterName: string) => string;
  confirmUnderstanding: (id: string, extractedDetails?: ExtractedSignal) => void;
  assembleContext: (id: string) => void;
  generateDecision: (id: string) => void;
  approveDecision: (id: string, priority: "P1"|"P2"|"P3"|"P4", teamId: string, technicianId: string) => void;
  // Technician Actions
  acceptTask: (taskId: string) => void;
  startTask: (taskId: string) => void;
  markTaskBlocked: (taskId: string, reason: string) => void;
  resumeTask: (taskId: string) => void;
  addEvidence: (taskId: string, evidence: Evidence) => void;
  completeTask: (taskId: string) => void;
  // Verification & Outcomes
  verifyResolution: (incidentId: string, result: "RESOLVED" | "PARTIALLY_RESOLVED" | "NOT_RESOLVED", reason?: string) => void;
  closeIncident: (incidentId: string) => void;
}

// ==========================================
// STORE IMPLEMENTATION
// ==========================================

export const useOpsStore = create<OpsStore>()(
  persist(
    (set, get) => ({
      incidents: {},
      tasks: {},
      outcomes: {},

      resetDemo: () => set({ incidents: {}, tasks: {}, outcomes: {} }),

      reportIncident: (signal: string, reporterName: string) => {
        const id = "OP-2048";
        
        // Prevent duplicate creation in demo if it exists
        if (get().incidents[id]) {
            return id; 
        }

        const newIncident: Incident = {
          ...createDemoIncident(),
          originalSignal: signal,
          status: "UNDERSTANDING",
          events: [
            {
              id: "evt-1",
              timestamp: new Date().toISOString(),
              type: "SIGNAL_RECEIVED",
              actor: { name: reporterName, role: "Reporter" },
              description: signal,
            },
            {
              id: "evt-2",
              timestamp: new Date().toISOString(),
              type: "UNDERSTANDING_STARTED",
              actor: { name: "Gemini", role: "System" },
              description: "Extracted location, asset, water leakage, and HVAC category.",
            }
          ]
        };

        set((state) => ({
          incidents: { ...state.incidents, [id]: newIncident }
        }));
        
        return id;
      },

      confirmUnderstanding: (id: string, extractedDetails?: ExtractedSignal) => {
        const incident = get().incidents[id];
        if (!incident) throw new Error("Incident not found");
        if (incident.status !== "UNDERSTANDING") throw new Error(`Invalid transition from ${incident.status} to CONTEXTUALIZED`);

        set((state) => {
          const updated = { ...state.incidents[id] };
          updated.status = "CONTEXTUALIZED";
          updated.extractedSignal = extractedDetails || MOCK_EXTRACTED_SIGNAL;
          
          updated.events = [...updated.events, {
            id: `evt-${Date.now()}`,
            timestamp: new Date().toISOString(),
            type: "CONTEXT_ASSEMBLED",
            actor: { name: "OpsPilot", role: "System" },
            description: "Connected AC-204 history, room occupancy, team capacity, and policy.",
          }];
          
          return { incidents: { ...state.incidents, [id]: updated } };
        });
      },

      assembleContext: (id: string) => {
        const incident = get().incidents[id];
        if (!incident) throw new Error("Incident not found");
        // We allow assembling context in CONTEXTUALIZED state as it transitions to DECISION_PENDING
        if (incident.status !== "CONTEXTUALIZED") throw new Error(`Invalid transition from ${incident.status} to DECISION_PENDING`);

        set((state) => {
          const updated = { ...state.incidents[id] };
          updated.context = MOCK_CONTEXT;
          return { incidents: { ...state.incidents, [id]: updated } };
        });
      },

      generateDecision: (id: string) => {
         const incident = get().incidents[id];
         if (!incident) throw new Error("Incident not found");
         if (incident.status !== "CONTEXTUALIZED") throw new Error(`Invalid transition from ${incident.status} to DECISION_PENDING/AWAITING_APPROVAL`);
         
         set((state) => {
           const updated = { ...state.incidents[id] };
           updated.decision = MOCK_DECISION;
           updated.status = MOCK_DECISION.approvalRequired ? "AWAITING_APPROVAL" : "DECISION_PENDING";
           updated.priority = MOCK_DECISION.recommendedPriority;
           
           updated.events = [...updated.events, 
            {
              id: `evt-d1-${Date.now()}`,
              timestamp: new Date().toISOString(),
              type: "DECISION_GENERATED",
              actor: { name: "Laya", role: "Decision system" },
              description: `OpsPilot recommended ${MOCK_DECISION.recommendedPriority} / ${MOCK_TEAM.name} / ${MOCK_PERSON_TECHNICIAN.name}`,
              metadata: { confidence: MOCK_DECISION.confidence }
            },
            {
              id: `evt-d2-${Date.now()}`,
              timestamp: new Date().toISOString(),
              type: "POLICY_APPLIED",
              actor: { name: "Policy engine", role: "Governance" },
              description: MOCK_DECISION.policyResult?.message || "Policy applied",
            }
           ];
           
           return { incidents: { ...state.incidents, [id]: updated } };
         });
      },

      approveDecision: (id: string, priority: "P1"|"P2"|"P3"|"P4", teamId: string, technicianId: string) => {
        const incident = get().incidents[id];
        if (!incident) throw new Error("Incident not found");
        if (incident.status !== "AWAITING_APPROVAL" && incident.status !== "DECISION_PENDING") {
           throw new Error(`Invalid transition from ${incident.status} to ASSIGNED`);
        }

        set((state) => {
          const updated = { ...state.incidents[id] };
          updated.status = "ASSIGNED";
          updated.priority = priority;
          
          // Create the associated task
          const taskId = "TASK-812";
          updated.taskId = taskId;
          
          updated.events = [...updated.events, {
            id: `evt-assign-${Date.now()}`,
            timestamp: new Date().toISOString(),
            type: "DECISION_APPROVED",
            actor: { name: MOCK_PERSON_SUPERVISOR.name, role: "Supervisor" },
            description: `Task assigned to ${MOCK_PERSON_TECHNICIAN.name}`,
          }];

          const newTask: Task = {
            id: taskId,
            incidentId: id,
            title: `Inspect and repair ${updated.context?.asset?.name || "Asset"}`,
            assigneeId: technicianId,
            teamId: teamId,
            status: "Assigned",
            evidence: [],
          };

          return { 
            incidents: { ...state.incidents, [id]: updated },
            tasks: { ...state.tasks, [taskId]: newTask }
          };
        });
      },

      acceptTask: (taskId: string) => {
        const task = get().tasks[taskId];
        if (!task) throw new Error("Task not found");
        if (task.status !== "Assigned") throw new Error(`Invalid transition from ${task.status} to Accepted`);
        const incidentId = task.incidentId;
        const actorName = task.assigneeId === MOCK_PERSON_TECHNICIAN.id ? MOCK_PERSON_TECHNICIAN.name : "Technician";

        set((state) => {
          const updatedTask = { ...state.tasks[taskId], status: "Accepted" as const };
          const updatedIncident = { ...state.incidents[incidentId] };
          
          updatedIncident.events = [...updatedIncident.events, {
            id: `evt-acc-${Date.now()}`,
            timestamp: new Date().toISOString(),
            type: "TASK_ACCEPTED",
            actor: { name: actorName, role: "Technician" },
            description: `accepted ${taskId}`,
          }];

          return {
            tasks: { ...state.tasks, [taskId]: updatedTask },
            incidents: { ...state.incidents, [incidentId]: updatedIncident }
          };
        });
      },

      startTask: (taskId: string) => {
        const task = get().tasks[taskId];
        if (!task) throw new Error("Task not found");
        if (task.status !== "Accepted") throw new Error(`Invalid transition from ${task.status} to In Progress`);
        const incidentId = task.incidentId;
        const actorName = task.assigneeId === MOCK_PERSON_TECHNICIAN.id ? MOCK_PERSON_TECHNICIAN.name : "Technician";

        set((state) => {
          const updatedTask = { ...state.tasks[taskId], status: "In Progress" as const };
          const updatedIncident = { ...state.incidents[incidentId], status: "IN_PROGRESS" as const };
          
          updatedIncident.events = [...updatedIncident.events, {
            id: `evt-start-${Date.now()}`,
            timestamp: new Date().toISOString(),
            type: "WORK_STARTED",
            actor: { name: actorName, role: "Technician" },
            description: `started work on ${taskId}`,
          }];

          return {
            tasks: { ...state.tasks, [taskId]: updatedTask },
            incidents: { ...state.incidents, [incidentId]: updatedIncident }
          };
        });
      },

      markTaskBlocked: (taskId: string, reason: string) => {
        const task = get().tasks[taskId];
        if (!task) throw new Error("Task not found");
        const incidentId = task.incidentId;
        const actorName = task.assigneeId === MOCK_PERSON_TECHNICIAN.id ? MOCK_PERSON_TECHNICIAN.name : "Technician";

        set((state) => {
          const updatedTask = { ...state.tasks[taskId], status: "Blocked" as const };
          const updatedIncident = { ...state.incidents[incidentId], status: "BLOCKED" as const };
          
          updatedIncident.events = [...updatedIncident.events, {
            id: `evt-block-${Date.now()}`,
            timestamp: new Date().toISOString(),
            type: "TASK_BLOCKED",
            actor: { name: actorName, role: "Technician" },
            description: `blocked ${taskId}: ${reason}`,
          }];

          return {
            tasks: { ...state.tasks, [taskId]: updatedTask },
            incidents: { ...state.incidents, [incidentId]: updatedIncident }
          };
        });
      },

      resumeTask: (taskId: string) => {
        const task = get().tasks[taskId];
        if (!task) throw new Error("Task not found");
        const incidentId = task.incidentId;
        const actorName = task.assigneeId === MOCK_PERSON_TECHNICIAN.id ? MOCK_PERSON_TECHNICIAN.name : "Technician";

        set((state) => {
          const updatedTask = { ...state.tasks[taskId], status: "In Progress" as const };
          const updatedIncident = { ...state.incidents[incidentId], status: "IN_PROGRESS" as const };
          
          updatedIncident.events = [...updatedIncident.events, {
            id: `evt-resume-${Date.now()}`,
            timestamp: new Date().toISOString(),
            type: "WORK_RESUMED",
            actor: { name: actorName, role: "Technician" },
            description: `resumed work on ${taskId}`,
          }];

          return {
            tasks: { ...state.tasks, [taskId]: updatedTask },
            incidents: { ...state.incidents, [incidentId]: updatedIncident }
          };
        });
      },

      addEvidence: (taskId: string, evidence: Evidence) => {
        const task = get().tasks[taskId];
        if (!task) throw new Error("Task not found");
        const incidentId = task.incidentId;
        const actorName = task.assigneeId === MOCK_PERSON_TECHNICIAN.id ? MOCK_PERSON_TECHNICIAN.name : "Technician";

        set((state) => {
          const updatedTask = { ...state.tasks[taskId] };
          updatedTask.evidence = [...updatedTask.evidence, evidence];

          const updatedIncident = { ...state.incidents[incidentId] };
          updatedIncident.events = [...updatedIncident.events, {
            id: `evt-ev-${Date.now()}`,
            timestamp: evidence.capturedAt,
            type: "EVIDENCE_ADDED",
            actor: { name: actorName, role: "Technician" },
            description: `added ${evidence.type.toLowerCase()} evidence`,
            metadata: { evidenceId: evidence.id }
          }];

          return {
            tasks: { ...state.tasks, [taskId]: updatedTask },
            incidents: { ...state.incidents, [incidentId]: updatedIncident }
          };
        });
      },

      completeTask: (taskId: string) => {
        const task = get().tasks[taskId];
        if (!task) throw new Error("Task not found");
        if (task.status !== "In Progress") throw new Error(`Invalid transition from ${task.status} to Completed`);
        const incidentId = task.incidentId;
        const actorName = task.assigneeId === MOCK_PERSON_TECHNICIAN.id ? MOCK_PERSON_TECHNICIAN.name : "Technician";

        set((state) => {
          const updatedTask = { ...state.tasks[taskId], status: "Completed" as const };
          const updatedIncident = { ...state.incidents[incidentId], status: "AWAITING_VERIFICATION" as const };
          
          updatedIncident.events = [...updatedIncident.events, {
            id: `evt-comp-${Date.now()}`,
            timestamp: new Date().toISOString(),
            type: "TASK_COMPLETED",
            actor: { name: actorName, role: "Technician" },
            description: `completed ${taskId}`,
          }];

          return {
            tasks: { ...state.tasks, [taskId]: updatedTask },
            incidents: { ...state.incidents, [incidentId]: updatedIncident }
          };
        });
      },

      verifyResolution: (incidentId: string, result: "RESOLVED" | "PARTIALLY_RESOLVED" | "NOT_RESOLVED", reason?: string) => {
        const incident = get().incidents[incidentId];
        if (!incident) throw new Error("Incident not found");
        if (incident.status !== "AWAITING_VERIFICATION") throw new Error(`Invalid transition from ${incident.status}`);

        set((state) => {
          const updatedIncident = { ...state.incidents[incidentId] };
          let updatedTask = state.tasks[incident.taskId!] ? { ...state.tasks[incident.taskId!] } : undefined;
          
          let eventType = "";
          let eventDesc = "";

          const outcomeId = `OUT-${Date.now()}`;
          const newOutcome: Outcome = {
            id: outcomeId,
            incidentId,
            taskId: incident.taskId,
            assetId: incident.context?.asset?.id,
            locationId: incident.context?.location?.id,
            type: result,
            summary: reason || "Verification completed",
            verifiedBy: MOCK_PERSON_SUPERVISOR.name,
            verifiedAt: new Date().toISOString(),
            resolutionAction: "Verified",
          };

          if (result === "RESOLVED") {
            updatedIncident.status = "RESOLVED";
            eventType = "RESOLUTION_CONFIRMED";
            eventDesc = `Resolution verified by supervisor`;
            
            // Operational Memory Update: append history to asset
            if (updatedIncident.context?.assetHistory) {
               updatedIncident.context.assetHistory = [
                 { id: incidentId, title: incident.extractedSignal?.issue || "Issue", status: "Resolved", resolvedAgo: "Just now" },
                 ...updatedIncident.context.assetHistory
               ];
            } else if (updatedIncident.context) {
               updatedIncident.context.assetHistory = [
                 { id: incidentId, title: incident.extractedSignal?.issue || "Issue", status: "Resolved", resolvedAgo: "Just now" }
               ];
            }
          } else if (result === "PARTIALLY_RESOLVED" || result === "NOT_RESOLVED") {
            updatedIncident.status = "REWORK_REQUIRED";
            eventType = "VERIFICATION_FAILED";
            eventDesc = `Verification failed: ${reason}`;
            if (updatedTask) {
              updatedTask.status = "Assigned";
            }
          }

          updatedIncident.events = [...updatedIncident.events, {
            id: `evt-verif-${Date.now()}`,
            timestamp: new Date().toISOString(),
            type: eventType,
            actor: { name: MOCK_PERSON_SUPERVISOR.name, role: "Supervisor" },
            description: eventDesc,
          }, {
            id: `evt-out-${Date.now()}`,
            timestamp: new Date().toISOString(),
            type: "OUTCOME_RECORDED",
            actor: { name: "System", role: "System" },
            description: `Outcome recorded into operational memory`,
          }];

          return {
            incidents: { ...state.incidents, [incidentId]: updatedIncident },
            ...(updatedTask ? { tasks: { ...state.tasks, [updatedTask.id]: updatedTask } } : {}),
            outcomes: { ...state.outcomes, [outcomeId]: newOutcome }
          };
        });
      },

      closeIncident: (incidentId: string) => {
        const incident = get().incidents[incidentId];
        if (!incident) throw new Error("Incident not found");
        if (incident.status !== "RESOLVED") throw new Error(`Invalid transition from ${incident.status}`);

        set((state) => {
          const updatedIncident = { ...state.incidents[incidentId], status: "CLOSED" as const };
          updatedIncident.events = [...updatedIncident.events, {
            id: `evt-close-${Date.now()}`,
            timestamp: new Date().toISOString(),
            type: "INCIDENT_CLOSED",
            actor: { name: MOCK_PERSON_SUPERVISOR.name, role: "Supervisor" },
            description: `Incident closed`,
          }];
          return {
            incidents: { ...state.incidents, [incidentId]: updatedIncident }
          };
        });
      },

    }),
    {
      name: "opspilot-storage", // local storage key
    }
  )
);
