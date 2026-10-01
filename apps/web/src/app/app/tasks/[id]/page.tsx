"use client"

import { useEffect, useState, useCallback } from "react"
import { useParams, useRouter } from "next/navigation"
import Link from "next/link"
import {
  ChevronRight, MapPin, Clock, Camera, Check,
  FileText, Image as ImageIcon, Loader2, AlertTriangle,
  RefreshCw, User, Calendar, ArrowRight,
} from "lucide-react"

import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent } from "@/components/ui/card"
import {
  TaskApi, EvidenceApi, VerificationApi,
  BackendTask, BackendEvidence,
  isApiError,
} from "@/domain/api/client"

// ------------------------------------------------------------------
// Status display helpers (backend is SCREAMING_SNAKE_CASE)
// ------------------------------------------------------------------
function statusLabel(status: string): string {
  return status.replace(/_/g, " ")
}

function statusColor(status: string): string {
  switch (status) {
    case "PENDING":     return "bg-gray-100 text-gray-700"
    case "ASSIGNED":    return "bg-blue-100 text-blue-800"
    case "ACCEPTED":    return "bg-indigo-100 text-indigo-800"
    case "IN_PROGRESS": return "bg-yellow-100 text-yellow-800"
    case "COMPLETED":   return "bg-green-100 text-green-800"
    case "BLOCKED":     return "bg-red-100 text-red-800"
    default:            return "bg-gray-100 text-gray-600"
  }
}

function timeAgo(iso: string): string {
  const diff = Date.now() - new Date(iso).getTime()
  const mins = Math.floor(diff / 60000)
  if (mins < 1) return "just now"
  if (mins < 60) return `${mins}m ago`
  const hrs = Math.floor(mins / 60)
  if (hrs < 24) return `${hrs}h ago`
  return `${Math.floor(hrs / 24)}d ago`
}

// ------------------------------------------------------------------
// Demo actor (demo-only limitation — no real auth in this phase)
// ------------------------------------------------------------------
const DEMO_ACTOR = "Ravi Kumar"

// ------------------------------------------------------------------
// Component
// ------------------------------------------------------------------
export default function TaskDetailPage() {
  const params  = useParams()
  const router  = useRouter()
  const taskId  = params.id as string

  const [task,     setTask]     = useState<BackendTask | null>(null)
  const [evidence, setEvidence] = useState<BackendEvidence[]>([])
  const [loading,  setLoading]  = useState(true)
  const [error,    setError]    = useState<string | null>(null)
  const [actionLoading, setActionLoading] = useState<string | null>(null)
  const [showEvidenceModal, setShowEvidenceModal] = useState(false)
  const [evidenceNote, setEvidenceNote] = useState("")
  const [uploadingEvidence, setUploadingEvidence] = useState(false)

  // ------------------------------------------------------------------
  // Fetch task + evidence from authoritative backend
  // ------------------------------------------------------------------
  const fetchTask = useCallback(async () => {
    setLoading(true)
    setError(null)
    try {
      const t = await TaskApi.get(taskId)
      setTask(t)
      // Also load evidence list
      const ev = await EvidenceApi.list(taskId)
      const serverEvidence = Array.isArray(ev) ? ev : (ev as any)?.evidence || []
      
      // Merge with locally cached evidence
      const { getCachedEvidence, cacheEvidence } = await import("@/lib/offlineSync")
      const localEv = getCachedEvidence(taskId)
      const mergedEv = [...serverEvidence, ...localEv.filter((le: any) => !serverEvidence.some((se: any) => se.id === le.id))]
      setEvidence(mergedEv)
      cacheEvidence(taskId, mergedEv)
    } catch (e) {
      // Fallback to offline cached task & evidence if network is unavailable
      const { getCachedTasks, getCachedEvidence } = await import("@/lib/offlineSync")
      const cachedTasks = getCachedTasks()
      const cachedTask = cachedTasks.find((ct: any) => ct.id === taskId)
      if (cachedTask) {
        setTask(cachedTask)
        setEvidence(getCachedEvidence(taskId))
        setError(null)
      } else if (isApiError(e) && e.status === 404) {
        router.push("/app/technician")
      } else {
        setError(isApiError(e) ? e.message : "Could not load task from backend.")
      }
    } finally {
      setLoading(false)
    }
  }, [taskId, router])

  useEffect(() => { fetchTask() }, [fetchTask])

  // ------------------------------------------------------------------
  // Actions — attempt backend first; queue offline operation on network failure
  // ------------------------------------------------------------------
  const doAction = async (action: "start" | "complete") => {
    if (!task) return
    setActionLoading(action)
    try {
      if (action === "start") {
        await TaskApi.start(taskId, DEMO_ACTOR)
      } else if (action === "complete") {
        await TaskApi.complete(taskId, DEMO_ACTOR)
      }
      await fetchTask()                // refetch authoritative state
    } catch (e) {
      if (!isApiError(e)) {
        // Network offline — queue operation locally
        const { queueOfflineOperation } = await import("@/lib/offlineSync")
        const opType = action === "start" ? "START_TASK" : "COMPLETE_TASK"
        queueOfflineOperation(opType, taskId, { actor: DEMO_ACTOR })
        setTask((prev) => prev ? { ...prev, status: action === "start" ? "IN_PROGRESS" : "COMPLETED" } : null)
        alert(`Network unavailable. Task ${action} action queued locally (Pending Sync).`)
      } else {
        alert(`Action failed (${e.status}): ${e.message}`)
      }
    } finally {
      setActionLoading(null)
    }
  }

  const submitEvidence = async () => {
    if (!evidenceNote.trim()) return
    setUploadingEvidence(true)
    try {
      await EvidenceApi.submit(taskId, "Note", DEMO_ACTOR, evidenceNote)
      setEvidenceNote("")
      setShowEvidenceModal(false)
      await fetchTask()                // refetch to get updated evidence list
    } catch (e) {
      if (!isApiError(e)) {
        // Network offline — queue evidence locally
        const { queueOfflineOperation } = await import("@/lib/offlineSync")
        queueOfflineOperation("SUBMIT_EVIDENCE", taskId, {
          evidence_type: "Note",
          actor: DEMO_ACTOR,
          notes: evidenceNote
        })
        const newLocalEv = {
          id: `ev-local-${Date.now()}`,
          task_id: taskId,
          evidence_type: "Note",
          submitted_by: DEMO_ACTOR,
          notes: evidenceNote,
          created_at: new Date().toISOString(),
        }
        setEvidence((prev) => [...prev, newLocalEv])
        setEvidenceNote("")
        setShowEvidenceModal(false)
        alert("Network unavailable. Evidence saved locally on device (Pending Sync).")
      } else {
        alert(isApiError(e) ? e.message : "Evidence submission failed.")
      }
    } finally {
      setUploadingEvidence(false)
    }
  }

  // ------------------------------------------------------------------
  // Render states
  // ------------------------------------------------------------------
  if (loading) {
    return (
      <div className="flex items-center justify-center h-64">
        <Loader2 className="h-6 w-6 animate-spin text-content-muted mr-3" />
        <span className="text-content-secondary">Loading task from backend…</span>
      </div>
    )
  }

  if (error) {
    return (
      <div className="max-w-3xl mx-auto">
        <Card className="p-6 border-red-200 bg-red-50">
          <div className="flex items-start gap-3">
            <AlertTriangle className="h-5 w-5 text-red-500 shrink-0" />
            <div>
              <p className="font-medium text-red-800">Could not load task</p>
              <p className="text-small text-red-600 mt-1">{error}</p>
              <Button variant="outline" size="sm" className="mt-3" onClick={fetchTask}>Retry</Button>
            </div>
          </div>
        </Card>
      </div>
    )
  }

  if (!task) return null

  const isInProgress = task.status === "IN_PROGRESS"
  const isCompleted  = task.status === "COMPLETED"
  const isAssigned   = task.status === "ASSIGNED"
  const isAccepted   = task.status === "ACCEPTED"

  return (
    <div className="max-w-3xl mx-auto space-y-6 pb-32 p-4 sm:p-0">

      {/* Breadcrumb */}
      <nav className="flex items-center text-small text-content-secondary gap-2">
        <Link href="/app/technician" className="hover:text-content-primary transition-colors">My Work</Link>
        <ChevronRight className="h-4 w-4" />
        <Link href="/app/tasks" className="hover:text-content-primary transition-colors">Tasks</Link>
        <ChevronRight className="h-4 w-4" />
        <span className="text-content-primary font-medium font-mono">{task.id}</span>
      </nav>

      {/* Header */}
      <div>
        <div className="flex flex-wrap items-center gap-2 mb-2">
          <span className={`text-xs font-medium px-2 py-0.5 rounded-full ${statusColor(task.status)}`}>
            {statusLabel(task.status)}
          </span>
          <Button variant="ghost" size="sm" onClick={fetchTask} className="h-7 px-2 text-content-muted">
            <RefreshCw className="h-3.5 w-3.5 mr-1" /> Refresh
          </Button>
        </div>
        <h1 className="text-h2 font-semibold text-content-primary">{task.title}</h1>
        {task.description && (
          <p className="text-body text-content-secondary mt-1">{task.description}</p>
        )}
        <p className="text-small text-content-secondary mt-1">
          Incident:{" "}
          <Link href={`/app/incidents/${task.incident_id}`} className="underline underline-offset-2 hover:text-content-primary">
            {task.incident_id}
          </Link>
        </p>
      </div>

      {/* Info Grid */}
      <div className="grid grid-cols-2 gap-3 text-small">
        <div className="bg-canvas p-3 rounded-lg border border-border">
          <div className="flex items-center gap-1.5 text-content-secondary mb-1">
            <User className="h-3.5 w-3.5" /> Assignee
          </div>
          <div className="font-medium text-content-primary">{task.assigned_to || "Unassigned"}</div>
        </div>
        <div className="bg-canvas p-3 rounded-lg border border-border">
          <div className="flex items-center gap-1.5 text-content-secondary mb-1">
            <MapPin className="h-3.5 w-3.5" /> Incident
          </div>
          <div className="font-medium font-mono text-content-primary">{task.incident_id}</div>
        </div>
        <div className="bg-canvas p-3 rounded-lg border border-border">
          <div className="flex items-center gap-1.5 text-content-secondary mb-1">
            <Calendar className="h-3.5 w-3.5" /> Created
          </div>
          <div className="font-medium text-content-primary">{timeAgo(task.created_at)}</div>
        </div>
        <div className="bg-canvas p-3 rounded-lg border border-border">
          <div className="flex items-center gap-1.5 text-content-secondary mb-1">
            <Clock className="h-3.5 w-3.5" /> Updated
          </div>
          <div className="font-medium text-content-primary">{timeAgo(task.updated_at)}</div>
        </div>
      </div>

      {/* Evidence Card */}
      <Card className="shadow-none border-border">
        <div className="p-4 border-b border-border flex justify-between items-center">
          <h3 className="font-semibold flex items-center gap-2">
            <Camera className="h-4 w-4 text-content-muted" />
            Evidence ({evidence.length})
          </h3>
          {isInProgress && (
            <Button variant="ghost" size="sm" onClick={() => setShowEvidenceModal(true)}>
              Add Note
            </Button>
          )}
        </div>
        <CardContent className="p-4">
          {evidence.length === 0 ? (
            <div className="text-small text-content-secondary text-center py-6 bg-canvas rounded-lg border border-dashed border-border">
              {isInProgress
                ? "No evidence captured yet. Add a note to proceed."
                : "No evidence submitted."}
            </div>
          ) : (
            <div className="space-y-3">
              {evidence.map((ev) => (
                <div key={ev.id} className="flex items-start gap-3 p-3 bg-canvas rounded-lg border border-border">
                  <div className="bg-surface p-2 rounded shrink-0">
                    {ev.evidence_type === "Photo" ? (
                      <ImageIcon className="h-4 w-4 text-content-muted" />
                    ) : (
                      <FileText className="h-4 w-4 text-content-muted" />
                    )}
                  </div>
                  <div className="flex-1 min-w-0">
                    <div className="flex items-center gap-2 mb-0.5">
                      <span className="text-small font-medium">{ev.evidence_type}</span>
                      <span className="text-caption text-content-muted">by {ev.submitted_by}</span>
                    </div>
                    {ev.notes && <p className="text-small text-content-secondary">{ev.notes}</p>}
                    <p className="text-caption text-content-muted mt-1 font-mono">{ev.id}</p>
                  </div>
                  <span className="text-caption text-content-muted shrink-0">
                    {new Date(ev.created_at).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}
                  </span>
                </div>
              ))}
            </div>
          )}
        </CardContent>
      </Card>

      {/* Verification Link (when completed) */}
      {isCompleted && (
        <Card className="p-4 border-green-200 bg-green-50">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-3">
              <Check className="h-5 w-5 text-green-600" />
              <div>
                <p className="font-medium text-green-800">Task completed</p>
                <p className="text-small text-green-700">Awaiting supervisor verification</p>
              </div>
            </div>
            <Button variant="outline" size="sm" asChild className="border-green-300">
              <Link href={`/app/incidents/${task.incident_id}/verification`}>
                Verification <ArrowRight className="h-3.5 w-3.5 ml-1" />
              </Link>
            </Button>
          </div>
        </Card>
      )}

      {/* Sticky Action Bar */}
      <div className="fixed bottom-0 left-0 right-0 bg-surface border-t border-border p-4 flex justify-end gap-3 z-50">
        {isAssigned && (
          <Button
            size="lg"
            onClick={() => doAction("start")}
            disabled={actionLoading === "start"}
          >
            {actionLoading === "start"
              ? <Loader2 className="mr-2 h-4 w-4 animate-spin" />
              : null}
            Start Work
          </Button>
        )}

        {isAccepted && (
          <Button
            size="lg"
            onClick={() => doAction("start")}
            disabled={actionLoading === "start"}
          >
            {actionLoading === "start"
              ? <Loader2 className="mr-2 h-4 w-4 animate-spin" />
              : null}
            Start Work
          </Button>
        )}

        {isInProgress && (
          <>
            <Button
              variant="outline"
              size="lg"
              onClick={() => setShowEvidenceModal(true)}
            >
              Add Evidence
            </Button>
            <Button
              size="lg"
              onClick={() => doAction("complete")}
              disabled={actionLoading === "complete" || evidence.length === 0}
              title={evidence.length === 0 ? "Add evidence before completing" : undefined}
            >
              {actionLoading === "complete"
                ? <Loader2 className="mr-2 h-4 w-4 animate-spin" />
                : null}
              Complete Task
            </Button>
          </>
        )}

        {isCompleted && (
          <div className="flex items-center px-4 py-2 text-green-700 font-medium bg-green-100 rounded-lg">
            <Check className="mr-2 h-4 w-4" /> Task Completed — Awaiting Verification
          </div>
        )}

        {!isAssigned && !isAccepted && !isInProgress && !isCompleted && (
          <span className="text-content-muted text-small">
            Status: {statusLabel(task.status)}
          </span>
        )}
      </div>

      {/* Evidence Note Modal */}
      {showEvidenceModal && (
        <div className="fixed inset-0 z-50 bg-black/60 flex items-end sm:items-center justify-center p-4">
          <div className="bg-surface rounded-t-2xl sm:rounded-2xl w-full max-w-md p-6 space-y-4">
            <h3 className="font-semibold text-content-primary">Add Evidence Note</h3>
            <textarea
              value={evidenceNote}
              onChange={(e) => setEvidenceNote(e.target.value)}
              placeholder="Describe the work performed or observation…"
              className="w-full min-h-[120px] p-3 rounded-lg border border-border bg-canvas text-small focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-brand-green"
              autoFocus
            />
            <div className="flex gap-3 justify-end">
              <Button
                variant="outline"
                onClick={() => { setShowEvidenceModal(false); setEvidenceNote("") }}
                disabled={uploadingEvidence}
              >
                Cancel
              </Button>
              <Button
                onClick={submitEvidence}
                disabled={uploadingEvidence || !evidenceNote.trim()}
              >
                {uploadingEvidence
                  ? <Loader2 className="mr-2 h-4 w-4 animate-spin" />
                  : null}
                Submit Evidence
              </Button>
            </div>
          </div>
        </div>
      )}
    </div>
  )
}
