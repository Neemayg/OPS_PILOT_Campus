/**
 * OpsPilot API Adapter Boundary (Handoff Preparation)
 * 
 * This file represents the future network edge of the OpsPilot frontend.
 * Currently, the UI relies on the `useOpsStore` Zustand mock for deterministic hackathon operation.
 * When the FastAPI backend is ready, this adapter will be implemented with `fetch` or `axios`.
 * 
 * Usage:
 * - Read NEXT_PUBLIC_API_URL to determine the backend location.
 * - Use standard HTTP methods to match the shared contract.
 */

import { Incident, Task, Outcome, Evidence } from "../models";

export const API_BASE_URL = process.env.NEXT_PUBLIC_API_URL || "mock";

export const isMockMode = API_BASE_URL === "mock";

/**
 * Example future API Client Interface.
 * Once implemented, React components will switch from `useOpsStore()`
 * to `useQuery` / `useMutation` wrapping these fetchers.
 */
export const OpsApiClient = {
  
  // Incidents
  getIncident: async (id: string): Promise<Incident> => {
    if (isMockMode) throw new Error("API not implemented in mock mode");
    const res = await fetch(`${API_BASE_URL}/api/v1/incidents/${id}`);
    if (!res.ok) throw new Error("Failed to fetch incident");
    return res.json();
  },

  reportIncident: async (signal: string, reporterName: string): Promise<Incident> => {
    if (isMockMode) throw new Error("API not implemented in mock mode");
    const res = await fetch(`${API_BASE_URL}/api/v1/incidents`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ signal, reporterName })
    });
    return res.json();
  },

  // State Transitions
  startUnderstanding: async (id: string): Promise<void> => {
    // ...
  },
  
  gatherContext: async (id: string): Promise<void> => {
    // ...
  },
  
  generateDecision: async (id: string): Promise<void> => {
    // ...
  },
  
  approveDecision: async (id: string, assigneeId: string, teamId: string): Promise<void> => {
    // ...
  },

  // Technician Actions
  acceptTask: async (taskId: string): Promise<void> => {
     // ...
  },

  startTask: async (taskId: string): Promise<void> => {
     // ...
  },

  addEvidence: async (taskId: string, evidence: Evidence): Promise<void> => {
     // ...
  },

  completeTask: async (taskId: string): Promise<void> => {
     // ...
  },

  // Verification & Outcomes
  verifyResolution: async (
    incidentId: string, 
    result: "RESOLVED" | "PARTIALLY_RESOLVED" | "NOT_RESOLVED", 
    reason?: string
  ): Promise<Outcome> => {
    if (isMockMode) throw new Error("API not implemented in mock mode");
    const res = await fetch(`${API_BASE_URL}/api/v1/incidents/${incidentId}/verify`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ result, reason })
    });
    return res.json();
  },

  // Analytics Aggregation (Frontend Contract Gap fulfilled)
  getAnalyticsOverview: async (): Promise<any> => {
    if (isMockMode) throw new Error("API not implemented in mock mode");
    const res = await fetch(`${API_BASE_URL}/api/v1/analytics/overview`);
    return res.json();
  }

};
