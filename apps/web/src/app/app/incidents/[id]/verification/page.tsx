"use client"

import { useEffect, useState, useCallback } from "react"
import { useParams, useRouter } from "next/navigation"
import Link from "next/link"
import {
  ChevronRight, ShieldCheck, AlertCircle, FileText,
  Camera, Info, Loader2, AlertTriangle, RefreshCw,
  CheckCircle, Clock, XCircle,
} from "lucide-react"

import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent } from "@/components/ui/card"
import {
  IncidentApi, TaskApi, EvidenceApi, VerificationApi,
  BackendIncident, BackendTask, BackendEvidence,
  isApiError,
} from "@/domain/api/client"

// ------------------------------------------------------------------
// Backend VerificationResponse shape (from domain/verification.rs)
// ------------------------------------------------------------------
interface BackendVerification {
  id: string
  task_id: string
  incident_id: string
  verifier_id: string
  verifier_role: string
  result: string          // EVIDENCE_INCOMPLETE | READY_FOR_APPROVAL | VERIFIED | REJECTED | REWORK_REQUIRED
  verification_rule_version: string
  rule_trace: Array<{ rule_id: string; description: string; matched: boolean; effect: string }>
  evidence_ids: string[]
  checklist_status: Record<string, unknown>
  comments?: string
  created_at: string
}

// ------------------------------------------------------------------
// Result display helpers
// ------------------------------------------------------------------
function resultLabel(result: string): string {
  switch (result) {
    case "EVIDENCE_INCOMPLETE":       return "Evidence Incomplete"
    case "READY_FOR_APPROVAL":        return "Ready for Supervisor Approval"
    case "VERIFIED":                  return "Verified"
    case "REJECTED":                  return "Rejected"
    case "REWORK_REQUIRED":           return "Rework Required"
    case "VERIFICATION_UNAVAILABLE":  return "Verification Unavailable"
    default:                          return result.replace(/_/g, " ")
  }
}

function resultColor(result: string): string {
  switch (result) {
    case "VERIFIED":           return "bg-green-100 text-green-800 border-green-300"
    case "READY_FOR_APPROVAL": return "bg-blue-100 text-blue-800 border-blue-300"
    case "EVIDENCE_INCOMPLETE":return "bg-yellow-100 text-yellow-800 border-yellow-300"
    case "REWORK_REQUIRED":    return "bg-orange-100 text-orange-800 border-orange-300"
    case "REJECTED":           return "bg-red-100 text-red-800 border-red-300"
    default:                   return "bg-gray-100 text-gray-600 border-gray-300"
  }
}

function ResultIcon({ result }: { result: string }) {
  if (result === "VERIFIED") return <CheckCircle className="h-6 w-6 text-green-600" />
  if (result === "READY_FOR_APPROVAL") return <ShieldCheck className="h-6 w-6 text-blue-600" />
  if (result === "REWORK_REQUIRED" || result === "REJECTED") return <XCircle className="h-6 w-6 text-red-500" />
  return <Clock className="h-6 w-6 text-yellow-600" />
}

// Demo actor — documented demo-only limitation
const DEMO_SUPERVISOR = "supervisor-01"
const DEMO_AUTHORITY  = "SUPERVISOR"

// ------------------------------------------------------------------
// Component
// ------------------------------------------------------------------
export default function VerificationPage() {
  const router = useRouter()
  const params = useParams()
  const incidentId = params.id as string

  const [incident,     setIncident]     = useState<BackendIncident | null>(null)
  const [task,         setTask]         = useState<BackendTask | null>(null)
  const [evidence,     setEvidence]     = useState<BackendEvidence[]>([])
  const [verification, setVerification] = useState<BackendVerification | null>(null)

  const [loading,        setLoading]        = useState(true)
  const [error,          setError]          = useState<string | null>(null)
  const [actionLoading,  setActionLoading]  = useState<string | null>(null)
  const [reworkReason,   setReworkReason]   = useState("")
  const [showReworkForm, setShowReworkForm] = useState(false)
  const [verifyComments, setVerifyComments] = useState("")
  const [showVerifyForm, setShowVerifyForm] = useState(false)

  // ------------------------------------------------------------------
  // Fetch all needed state from backend
  // ------------------------------------------------------------------
  const fetchAll = useCallback(async () => {
    setLoading(true); setError(null)
    try {
      // 1. Get incident
      const inc = await IncidentApi.get(incidentId)
      setIncident(inc)

      // 2. Get tasks for this incident to find the active task
      const taskData = await TaskApi.list(incidentId)
      const tasks = Array.isArray(taskData) ? taskData : (taskData as any)?.tasks || []
      const activeTask = tasks.find((t: BackendTask) =>
        t.status === "COMPLETED" || t.status === "IN_PROGRESS" || t.status === "ASSIGNED"
      ) || tasks[0] || null
      setTask(activeTask)

      if (activeTask) {
        // 3. Get evidence for this task
        const evData = await EvidenceApi.list(activeTask.id)
        setEvidence(Array.isArray(evData) ? evData : (evData as any)?.evidence || [])

        // 4. Try to get current verification state (may 404 if not yet evaluated)
        try {
          const ver = await fetch(
            `${process.env.NEXT_PUBLIC_API_URL || "http://localhost:8000"}/api/v1/tasks/${activeTask.id}/verification`
          )
          if (ver.ok) {
            setVerification(await ver.json())
          }
        } catch {
          // Not yet evaluated — fine
        }
      }
    } catch (e) {
      if (isApiError(e) && e.status === 404) {
        router.push("/app/incidents")
      } else {
        setError(isApiError(e) ? e.message : "Could not load verification state from backend.")
      }
    } finally { setLoading(false) }
  }, [incidentId, router])

  useEffect(() => { fetchAll() }, [fetchAll])

  // ------------------------------------------------------------------
  // Evaluate verification (POST /api/v1/tasks/{id}/verification)
  // ------------------------------------------------------------------
  const evaluateVerification = async () => {
    if (!task) return
    setActionLoading("evaluate")
    try {
      const res = await fetch(
        `${process.env.NEXT_PUBLIC_API_URL || "http://localhost:8000"}/api/v1/tasks/${task.id}/verification`,
        { method: "POST", headers: { "Content-Type": "application/json" } }
      )
      if (!res.ok) throw new Error(`Evaluation failed (${res.status})`)
      const ver = await res.json()
      setVerification(ver)
    } catch (e) {
      alert(e instanceof Error ? e.message : "Verification evaluation failed.")
    } finally { setActionLoading(null) }
  }

  // ------------------------------------------------------------------
  // Approve verification (POST /api/v1/tasks/{id}/verify)
  // Backend owns this decision — supervisor only.
  // Frontend NEVER treats technician completion as verified.
  // Frontend NEVER treats AI positive result as verified.
  // ------------------------------------------------------------------
  const approveVerification = async () => {
    if (!task) return
    setActionLoading("approve")
    try {
      await VerificationApi.verify(task.id, DEMO_SUPERVISOR, verifyComments || undefined)
      setShowVerifyForm(false)
      await fetchAll()
    } catch (e) {
      alert(isApiError(e)
        ? `Verification rejected by backend (${e.status}): ${e.message}`
        : "Verification approval failed.")
    } finally { setActionLoading(null) }
  }

  // ------------------------------------------------------------------
  // Request rework (POST /api/v1/tasks/{id}/rework)
  // ------------------------------------------------------------------
  const requestRework = async () => {
    if (!task || !reworkReason.trim()) return
    setActionLoading("rework")
    try {
      await VerificationApi.requestRework(task.id, DEMO_SUPERVISOR, reworkReason)
      setShowReworkForm(false)
      setReworkReason("")
      await fetchAll()
    } catch (e) {
      alert(isApiError(e) ? e.message : "Rework request failed.")
    } finally { setActionLoading(null) }
  }

  // ------------------------------------------------------------------
  // Loading / Error states
  // ------------------------------------------------------------------
  if (loading) {
    return (
      <div className="flex items-center justify-center h-64">
        <Loader2 className="h-6 w-6 animate-spin text-content-muted mr-3" />
        <span className="text-content-secondary">Loading verification state from backend…</span>
      </div>
    )
  }

  if (error) {
    return (
      <div className="max-w-7xl mx-auto">
        <Card className="p-6 border-red-200 bg-red-50">
          <div className="flex items-start gap-3">
            <AlertTriangle className="h-5 w-5 text-red-500 shrink-0" />
            <div>
              <p className="font-medium text-red-800">Could not load verification state</p>
              <p className="text-small text-red-600 mt-1">{error}</p>
              <Button variant="outline" size="sm" className="mt-3" onClick={fetchAll}>Retry</Button>
            </div>
          </div>
        </Card>
      </div>
    )
  }

  if (!incident) return null

  return (
    <div className="max-w-7xl mx-auto space-y-8 pb-24">

      {/* Breadcrumb */}
      <nav className="flex items-center text-small text-content-secondary gap-2">
        <Link href="/app/incidents" className="hover:text-content-primary transition-colors">Incidents</Link>
        <ChevronRight className="h-4 w-4" />
        <Link href={`/app/incidents/${incidentId}`} className="hover:text-content-primary transition-colors">{incidentId}</Link>
        <ChevronRight className="h-4 w-4" />
        <span className="text-content-primary font-medium">Verification</span>
      </nav>

      {/* Header */}
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
        <div>
          <div className="flex items-center gap-3 mb-1">
            <span className="font-mono text-small text-content-secondary">{incidentId}</span>
            <Badge className="bg-brand-green-soft text-brand-green-dark">
              {task?.status === "COMPLETED" ? "Awaiting Verification" : "Verification"}
            </Badge>
          </div>
          <h1 className="text-h1 font-semibold text-content-primary">Review completed work</h1>
          <p className="text-small text-content-secondary mt-1">
            Verification is controlled by the backend. Supervisor action required to finalize.
          </p>
        </div>
        <Button variant="outline" size="sm" onClick={fetchAll}>
          <RefreshCw className="h-4 w-4 mr-2" /> Refresh
        </Button>
      </div>

      {/* No Task Found */}
      {!task && (
        <Card className="p-8 border-border text-center">
          <p className="text-content-secondary">No completed task found for this incident.</p>
          <p className="text-small text-content-muted mt-2">
            A task must be completed before verification can proceed.
          </p>
        </Card>
      )}

      {task && (
        <div className="grid md:grid-cols-3 gap-8">

          {/* Left Column */}
          <div className="md:col-span-2 space-y-6">

            {/* Evidence from backend */}
            <Card className="shadow-none border-border">
              <div className="p-6 pb-4 border-b border-border">
                <h2 className="text-h3 font-semibold flex items-center gap-2">
                  <Camera className="h-5 w-5 text-brand-green" />
                  Technician Evidence ({evidence.length})
                </h2>
              </div>
              <CardContent className="p-6">
                {evidence.length === 0 ? (
                  <div className="text-small text-content-secondary bg-yellow-50 border border-yellow-200 p-4 rounded-lg">
                    <AlertTriangle className="h-4 w-4 text-yellow-600 inline mr-2" />
                    No evidence submitted. Verification evaluation will return EVIDENCE_INCOMPLETE.
                  </div>
                ) : (
                  <div className="space-y-3">
                    {evidence.map((ev) => (
                      <div key={ev.id} className="flex items-start gap-3 p-3 bg-canvas rounded-lg border border-border">
                        <FileText className="h-4 w-4 text-content-muted shrink-0 mt-0.5" />
                        <div className="flex-1">
                          <div className="flex items-center gap-2 mb-0.5">
                            <span className="text-small font-medium">{ev.evidence_type}</span>
                            <span className="text-caption text-content-muted">by {ev.submitted_by}</span>
                          </div>
                          {ev.notes && <p className="text-small text-content-secondary">{ev.notes}</p>}
                          <p className="text-caption font-mono text-content-muted mt-1">{ev.id}</p>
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

            {/* Backend Verification State */}
            <Card className="shadow-none border-border">
              <div className="p-6 pb-4 border-b border-border flex justify-between items-center">
                <h2 className="text-h3 font-semibold">Backend Verification Result</h2>
                {!verification && task.status === "COMPLETED" && (
                  <Button
                    size="sm"
                    onClick={evaluateVerification}
                    disabled={actionLoading === "evaluate"}
                  >
                    {actionLoading === "evaluate"
                      ? <Loader2 className="h-4 w-4 animate-spin mr-2" />
                      : null}
                    Evaluate
                  </Button>
                )}
              </div>
              <CardContent className="p-6">
                {!verification ? (
                  <div className="text-small text-content-muted text-center py-4">
                    {task.status === "COMPLETED"
                      ? "Verification has not been evaluated yet. Click Evaluate to run backend assessment."
                      : "Task must be completed before verification can be evaluated."}
                  </div>
                ) : (
                  <div className="space-y-4">
                    {/* Result badge — from backend, never inferred */}
                    <div className={`flex items-center gap-3 p-4 rounded-lg border ${resultColor(verification.result)}`}>
                      <ResultIcon result={verification.result} />
                      <div>
                        <p className="font-semibold">{resultLabel(verification.result)}</p>
                        <p className="text-caption mt-0.5">
                          Assessed by backend · {verification.verifier_id} ({verification.verifier_role})
                        </p>
                      </div>
                    </div>

                    {/* Rule Trace */}
                    {verification.rule_trace && verification.rule_trace.length > 0 && (
                      <div>
                        <p className="text-caption font-semibold text-content-secondary uppercase mb-2">Rule Trace</p>
                        <div className="space-y-2">
                          {verification.rule_trace.map((rule, i) => (
                            <div key={i} className="flex items-start gap-2 text-small">
                              {rule.matched
                                ? <CheckCircle className="h-4 w-4 text-green-500 shrink-0 mt-0.5" />
                                : <AlertCircle className="h-4 w-4 text-content-muted shrink-0 mt-0.5" />}
                              <div>
                                <span className="font-medium">{rule.rule_id}</span>
                                <span className="text-content-secondary"> — {rule.description}</span>
                                {rule.effect && <span className="text-content-muted"> ({rule.effect})</span>}
                              </div>
                            </div>
                          ))}
                        </div>
                      </div>
                    )}

                    {verification.comments && (
                      <div className="p-3 bg-canvas rounded-lg border border-border">
                        <p className="text-caption text-content-secondary uppercase font-semibold mb-1">Comments</p>
                        <p className="text-small">{verification.comments}</p>
                      </div>
                    )}

                    {/* Evidence IDs referenced by backend */}
                    {verification.evidence_ids.length > 0 && (
                      <div>
                        <p className="text-caption text-content-secondary uppercase font-semibold mb-1">
                          Evidence Referenced ({verification.evidence_ids.length})
                        </p>
                        <div className="flex flex-wrap gap-1">
                          {verification.evidence_ids.map(eid => (
                            <span key={eid} className="font-mono text-caption bg-surface border border-border px-2 py-0.5 rounded">
                              {eid}
                            </span>
                          ))}
                        </div>
                      </div>
                    )}

                    <p className="text-caption text-content-muted">
                      Rule version: {verification.verification_rule_version} ·{" "}
                      {new Date(verification.created_at).toLocaleString()}
                    </p>
                  </div>
                )}
              </CardContent>
            </Card>

            {/* Rework Form */}
            {showReworkForm && (
              <Card className="shadow-none border-orange-200 bg-orange-50">
                <CardContent className="p-6 space-y-4">
                  <h3 className="font-semibold text-orange-800">Request Rework</h3>
                  <textarea
                    value={reworkReason}
                    onChange={e => setReworkReason(e.target.value)}
                    placeholder="Describe what must be corrected…"
                    className="w-full min-h-[100px] p-3 rounded-lg border border-orange-300 bg-white text-small focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-orange-400"
                  />
                  <div className="flex gap-2 justify-end">
                    <Button variant="outline" onClick={() => { setShowReworkForm(false); setReworkReason("") }}>
                      Cancel
                    </Button>
                    <Button
                      className="bg-orange-600 hover:bg-orange-700 text-white"
                      onClick={requestRework}
                      disabled={actionLoading === "rework" || !reworkReason.trim()}
                    >
                      {actionLoading === "rework" ? <Loader2 className="h-4 w-4 animate-spin mr-2" /> : null}
                      Confirm Rework Request
                    </Button>
                  </div>
                </CardContent>
              </Card>
            )}

            {/* Approve Form */}
            {showVerifyForm && (
              <Card className="shadow-none border-green-200 bg-green-50">
                <CardContent className="p-6 space-y-4">
                  <h3 className="font-semibold text-green-800">Confirm Verification</h3>
                  <p className="text-small text-green-700">
                    This sends a supervisor approval to the backend. The backend makes the final verification decision.
                  </p>
                  <textarea
                    value={verifyComments}
                    onChange={e => setVerifyComments(e.target.value)}
                    placeholder="Optional supervisor comments…"
                    className="w-full min-h-[80px] p-3 rounded-lg border border-green-300 bg-white text-small focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-green-400"
                  />
                  <div className="flex gap-2 justify-end">
                    <Button variant="outline" onClick={() => setShowVerifyForm(false)}>Cancel</Button>
                    <Button
                      className="bg-green-600 hover:bg-green-700 text-white"
                      onClick={approveVerification}
                      disabled={actionLoading === "approve"}
                    >
                      {actionLoading === "approve" ? <Loader2 className="h-4 w-4 animate-spin mr-2" /> : null}
                      Submit to Backend
                    </Button>
                  </div>
                </CardContent>
              </Card>
            )}
          </div>

          {/* Right Column — Context */}
          <div>
            <Card className="shadow-none border-border sticky top-24">
              <div className="p-6 pb-4 border-b border-border">
                <h3 className="font-semibold">Task Context</h3>
              </div>
              <CardContent className="p-0">
                <div className="divide-y divide-border text-small">
                  <div className="p-4 px-6">
                    <p className="text-caption font-semibold tracking-wide uppercase text-brand-green-dark mb-1">Task</p>
                    <p className="font-mono">{task.id}</p>
                    <p className="text-content-secondary mt-0.5">{task.title}</p>
                  </div>
                  <div className="p-4 px-6">
                    <p className="text-caption font-semibold tracking-wide uppercase text-brand-green-dark mb-1">Status</p>
                    <p className="font-medium">{task.status.replace(/_/g, " ")}</p>
                  </div>
                  <div className="p-4 px-6">
                    <p className="text-caption font-semibold tracking-wide uppercase text-brand-green-dark mb-1">Assignee</p>
                    <p>{task.assigned_to || "Unassigned"}</p>
                  </div>
                  {verification && (
                    <div className={`p-4 px-6 ${verification.result === "VERIFIED" ? "bg-green-50" : "bg-warning-surface/30"}`}>
                      <p className="text-caption font-semibold tracking-wide uppercase text-brand-green-dark mb-1">
                        Backend Result
                      </p>
                      <p className="font-semibold">{resultLabel(verification.result)}</p>
                    </div>
                  )}
                  <div className="p-4 px-6 bg-yellow-50 border-yellow-200">
                    <p className="text-caption font-semibold tracking-wide uppercase text-yellow-700 mb-1">
                      Demo Limitation
                    </p>
                    <p className="text-yellow-700">
                      Actor identity is demo-only (supervisor-01). Real auth not implemented in this phase.
                    </p>
                  </div>
                </div>
              </CardContent>
            </Card>
          </div>
        </div>
      )}

      {/* Sticky Footer — Supervisor Actions */}
      {task && (
        <div className="fixed bottom-0 left-0 right-0 md:left-64 bg-canvas/90 backdrop-blur-md border-t border-border p-4 sm:px-8 flex justify-between items-center z-50">
          <div className="flex items-center gap-2 text-small text-content-secondary hidden sm:flex">
            <Info className="h-4 w-4" />
            {!verification && "Run evaluation first to assess backend verification state."}
            {verification?.result === "EVIDENCE_INCOMPLETE" && "Evidence is incomplete — technician must add more."}
            {verification?.result === "READY_FOR_APPROVAL" && "Backend has cleared for supervisor approval."}
            {verification?.result === "VERIFIED" && "Task is verified. Outcome will be recorded by backend."}
            {verification?.result === "REWORK_REQUIRED" && "Backend requires rework before approval."}
          </div>
          <div className="flex items-center gap-3 w-full sm:w-auto justify-end">
            <Button variant="outline" onClick={() => router.back()}>Cancel</Button>

            {/* Only show approve when backend says READY_FOR_APPROVAL */}
            {verification?.result === "READY_FOR_APPROVAL" && !showVerifyForm && !showReworkForm && (
              <>
                <Button
                  variant="outline"
                  className="border-orange-300 text-orange-700"
                  onClick={() => setShowReworkForm(true)}
                >
                  Request Rework
                </Button>
                <Button
                  className="bg-green-600 hover:bg-green-700 text-white"
                  onClick={() => setShowVerifyForm(true)}
                >
                  <ShieldCheck className="h-4 w-4 mr-2" /> Approve Verification
                </Button>
              </>
            )}

            {verification?.result === "VERIFIED" && (
              <div className="flex items-center gap-2 px-4 py-2 bg-green-100 text-green-800 rounded-lg font-medium">
                <CheckCircle className="h-4 w-4" /> Verified by Backend
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  )
}
