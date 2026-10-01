/**
 * OpsPilot Phase 9 — Offline-First Durable Sync Engine
 * 
 * Provides local caching of assigned technician tasks, local evidence capture,
 * a durable local operation queue, network/reachability detection, explicit state badging,
 * and automated/manual synchronization draining against the authoritative Axum backend.
 */

import { TaskApi, EvidenceApi, isApiError } from "@/domain/api/client";

export type SyncState = "CONFIRMED_SERVER" | "PENDING_SYNC" | "SYNCING" | "CONFLICT" | "OFFLINE_DRAFT" | "FAILED";

export interface OfflineOperation {
  id: string; // local_op_id
  type: "START_TASK" | "COMPLETE_TASK" | "SUBMIT_EVIDENCE";
  targetEntityId: string; // e.g. taskId
  payload: Record<string, any>;
  createdAt: string;
  retryCount: number;
  syncState: SyncState;
  lastError?: string;
  idempotencyKey: string;
}

const QUEUE_STORAGE_KEY = "opspilot_offline_queue";
const CACHED_TASKS_KEY = "opspilot_cached_tasks";
const CACHED_EVIDENCE_KEY = "opspilot_cached_evidence_prefix_";

// ==========================================
// 1. Connectivity & Reachability Detection
// ==========================================

export async function checkBackendReachability(): Promise<boolean> {
  if (typeof window === "undefined") return false;
  if (!navigator.onLine) return false;

  try {
    const backendUrl = process.env.NEXT_PUBLIC_API_URL || "http://localhost:8000";
    const res = await fetch(`${backendUrl}/health`, { method: "GET", signal: AbortSignal.timeout(3000) });
    return res.ok;
  } catch {
    return false;
  }
}

// Notify UI components of queue / sync changes
export function notifySyncStatusChange() {
  if (typeof window !== "undefined") {
    const pending = getPendingOperations();
    window.dispatchEvent(new CustomEvent("opspilot:sync_status", {
      detail: {
        pendingCount: pending.filter(op => op.syncState === "PENDING_SYNC" || op.syncState === "FAILED").length,
        hasConflicts: pending.some(op => op.syncState === "CONFLICT"),
        queue: pending,
      }
    }));
  }
}

// ==========================================
// 2. Local Queue Operations
// ==========================================

export function getPendingOperations(): OfflineOperation[] {
  if (typeof window === "undefined") return [];
  try {
    const raw = localStorage.getItem(QUEUE_STORAGE_KEY);
    return raw ? JSON.parse(raw) : [];
  } catch {
    return [];
  }
}

export function savePendingOperations(ops: OfflineOperation[]): void {
  if (typeof window === "undefined") return;
  try {
    localStorage.setItem(QUEUE_STORAGE_KEY, JSON.stringify(ops));
    notifySyncStatusChange();
  } catch (e) {
    console.error("Failed to persist offline queue to localStorage", e);
  }
}

export function queueOfflineOperation(
  type: OfflineOperation["type"],
  targetEntityId: string,
  payload: Record<string, any>
): OfflineOperation {
  const ops = getPendingOperations();
  const id = `op-off-${Date.now()}-${Math.random().toString(36).substring(2, 7)}`;
  const idempotencyKey = `idemp-${type.toLowerCase()}-${targetEntityId}-${Date.now()}`;

  const newOp: OfflineOperation = {
    id,
    type,
    targetEntityId,
    payload,
    createdAt: new Date().toISOString(),
    retryCount: 0,
    syncState: "PENDING_SYNC",
    idempotencyKey,
  };

  ops.push(newOp);
  savePendingOperations(ops);

  // Optimistically update local task cache if applicable
  if (type === "START_TASK") {
    updateCachedTaskStatus(targetEntityId, "IN_PROGRESS", "PENDING_SYNC");
  } else if (type === "COMPLETE_TASK") {
    updateCachedTaskStatus(targetEntityId, "COMPLETED", "PENDING_SYNC");
  } else if (type === "SUBMIT_EVIDENCE") {
    appendLocalEvidence(targetEntityId, {
      id: `ev-local-${Date.now()}`,
      task_id: targetEntityId,
      evidence_type: payload.evidence_type || "Note",
      submitted_by: payload.actor || "Technician",
      notes: payload.notes || "",
      created_at: new Date().toISOString(),
      syncState: "PENDING_SYNC",
    });
  }

  return newOp;
}

// ==========================================
// 3. Local Cache Operations
// ==========================================

export function cacheTasks(tasks: any[]): void {
  if (typeof window === "undefined") return;
  try {
    const enrichedTasks = tasks.map(t => ({
      ...t,
      syncState: t.syncState || "CONFIRMED_SERVER"
    }));
    localStorage.setItem(CACHED_TASKS_KEY, JSON.stringify(enrichedTasks));
  } catch (e) {
    console.error("Failed to cache tasks", e);
  }
}

export function getCachedTasks(): any[] {
  if (typeof window === "undefined") return [];
  try {
    const raw = localStorage.getItem(CACHED_TASKS_KEY);
    return raw ? JSON.parse(raw) : [];
  } catch {
    return [];
  }
}

export function updateCachedTaskStatus(taskId: string, status: string, syncState: SyncState): void {
  const cached = getCachedTasks();
  const index = cached.findIndex(t => t.id === taskId);
  if (index !== -1) {
    cached[index].status = status;
    cached[index].syncState = syncState;
    cacheTasks(cached);
  }
}

export function getCachedEvidence(taskId: string): any[] {
  if (typeof window === "undefined") return [];
  try {
    const raw = localStorage.getItem(`${CACHED_EVIDENCE_KEY}${taskId}`);
    return raw ? JSON.parse(raw) : [];
  } catch {
    return [];
  }
}

export function cacheEvidence(taskId: string, evidenceList: any[]): void {
  if (typeof window === "undefined") return;
  try {
    localStorage.setItem(`${CACHED_EVIDENCE_KEY}${taskId}`, JSON.stringify(evidenceList));
  } catch (e) {
    console.error("Failed to cache evidence", e);
  }
}

export function appendLocalEvidence(taskId: string, evidenceItem: any): void {
  const existing = getCachedEvidence(taskId);
  existing.push(evidenceItem);
  cacheEvidence(taskId, existing);
}

// ==========================================
// 4. Sync Drain Engine
// ==========================================

export async function drainSyncQueue(): Promise<{
  processed: number;
  succeeded: number;
  failed: number;
  conflicts: number;
}> {
  const isReachable = await checkBackendReachability();
  if (!isReachable) {
    return { processed: 0, succeeded: 0, failed: 0, conflicts: 0 };
  }

  const ops = getPendingOperations();
  if (ops.length === 0) {
    return { processed: 0, succeeded: 0, failed: 0, conflicts: 0 };
  }

  let succeeded = 0;
  let failed = 0;
  let conflicts = 0;

  const remainingOps: OfflineOperation[] = [];

  for (const op of ops) {
    if (op.syncState === "CONFIRMED_SERVER") continue;

    op.syncState = "SYNCING";
    savePendingOperations(ops);

    try {
      if (op.type === "START_TASK") {
        await TaskApi.start(op.targetEntityId, op.payload.actor || "Technician");
        updateCachedTaskStatus(op.targetEntityId, "IN_PROGRESS", "CONFIRMED_SERVER");
      } else if (op.type === "COMPLETE_TASK") {
        await TaskApi.complete(op.targetEntityId, op.payload.actor || "Technician");
        updateCachedTaskStatus(op.targetEntityId, "COMPLETED", "CONFIRMED_SERVER");
      } else if (op.type === "SUBMIT_EVIDENCE") {
        await EvidenceApi.submit(
          op.targetEntityId,
          op.payload.evidence_type || "Note",
          op.payload.actor || "Technician",
          op.payload.notes
        );
      }

      succeeded++;
      op.syncState = "CONFIRMED_SERVER";
    } catch (e) {
      if (isApiError(e) && (e.status === 409 || e.status === 400 || e.status === 422)) {
        // Backend conflict or invalid transition (e.g. supervisor updated task online)
        op.syncState = "CONFLICT";
        op.lastError = e.message;
        conflicts++;
        remainingOps.push(op);
      } else {
        // Network or server retryable failure
        op.syncState = "FAILED";
        op.retryCount += 1;
        op.lastError = isApiError(e) ? e.message : "Network/server error";
        failed++;
        remainingOps.push(op);
      }
    }
  }

  // Preserve failed & conflict ops in storage; remove successfully synced ones
  savePendingOperations(remainingOps);

  return {
    processed: ops.length,
    succeeded,
    failed,
    conflicts,
  };
}
