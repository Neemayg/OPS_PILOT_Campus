"use client"

import { useEffect, useState } from "react"
import { useParams, useRouter } from "next/navigation"
import Link from "next/link"
import {
  ChevronRight, Check, MapPin, Settings2, User, History,
  FileText, Users, AlertCircle, Loader2, AlertTriangle, RefreshCw
} from "lucide-react"

import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent } from "@/components/ui/card"
import {
  IncidentApi, UnderstandingApi, ContextApi, DecisionApi, PolicyApi, TaskApi, OutcomeApi,
  BackendIncident, BackendUnderstanding, BackendContext, BackendDecision,
  BackendPolicyEvaluation, BackendOutcome,
  isApiError,
} from "@/domain/api/client"

// ------------------------------------------------------------------
// Status → progress step mapping (using backend status strings)
// ------------------------------------------------------------------
const stepMap = [
  { id: 1, name: "Signal",       statuses: ["NEW", "reported"] },
  { id: 2, name: "Understanding",statuses: ["UNDERSTANDING", "understood"] },
  { id: 3, name: "Context",      statuses: ["CONTEXTUALIZED", "contextualized"] },
  { id: 4, name: "Decision",     statuses: ["DECISION_PENDING", "decided"] },
  { id: 5, name: "Policy",       statuses: ["AWAITING_APPROVAL", "policy_evaluated"] },
  { id: 6, name: "Assigned",     statuses: ["ASSIGNED", "assigned"] },
  { id: 7, name: "In Progress",  statuses: ["IN_PROGRESS", "in_progress"] },
  { id: 8, name: "Verification", statuses: ["AWAITING_VERIFICATION", "completed"] },
  { id: 9, name: "Resolved",     statuses: ["RESOLVED", "resolved", "CLOSED", "closed"] },
]

function getStepIndex(status: string): number {
  if (!status) return 0
  const upper = status.toUpperCase()
  const lower = status.toLowerCase()
  const idx = stepMap.findIndex(s => s.statuses.includes(upper) || s.statuses.includes(lower) || s.statuses.includes(status))
  return idx >= 0 ? idx : 0
}

function statusColor(status: string): string {
  if (!status) return "bg-gray-100 text-gray-600"
  switch (status.toUpperCase()) {
    case "NEW": case "REPORTED": return "bg-blue-100 text-blue-800"
    case "UNDERSTANDING": return "bg-purple-100 text-purple-800"
    case "CONTEXTUALIZED": return "bg-indigo-100 text-indigo-800"
    case "DECISION_PENDING": return "bg-yellow-100 text-yellow-800"
    case "AWAITING_APPROVAL": return "bg-orange-100 text-orange-800"
    case "ASSIGNED": return "bg-cyan-100 text-cyan-800"
    case "IN_PROGRESS": return "bg-green-100 text-green-800"
    case "AWAITING_VERIFICATION": return "bg-yellow-100 text-yellow-800"
    case "RESOLVED": case "CLOSED": return "bg-green-100 text-green-800"
    default: return "bg-gray-100 text-gray-600"
  }
}

// ------------------------------------------------------------------
// Component
// ------------------------------------------------------------------

export default function IncidentDetailPage() {
  const params = useParams()
  const router = useRouter()
  const id = params.id as string

  const [incident, setIncident] = useState<BackendIncident | null>(null)
  const [understanding, setUnderstanding] = useState<BackendUnderstanding | null>(null)
  const [context, setContext] = useState<BackendContext | null>(null)
  const [decision, setDecision] = useState<BackendDecision | null>(null)
  const [policy, setPolicy] = useState<BackendPolicyEvaluation | null>(null)
  const [outcome, setOutcome] = useState<BackendOutcome | null>(null)

  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [actionLoading, setActionLoading] = useState<string | null>(null)

  const runFullPipeline = async () => {
    setActionLoading("pipeline")
    try {
      const u = await UnderstandingApi.trigger(id)
      setUnderstanding(u)

      const c = await ContextApi.trigger(id)
      setContext(c)

      const d = await DecisionApi.trigger(id)
      setDecision(d)

      const p = await PolicyApi.trigger(id)
      setPolicy(p)

      if (p.result === "APPROVED" || p.result === "REQUIRES_APPROVAL") {
        try { await TaskApi.create(id) } catch { /* ignore if task already exists */ }
      }

      const updatedInc = await IncidentApi.get(id)
      setIncident(updatedInc)
    } catch (e) {
      console.warn("Auto pipeline error:", e)
    } finally {
      setActionLoading(null)
    }
  }

  const fetchIncident = async () => {
    setLoading(true)
    setError(null)
    try {
      const inc = await IncidentApi.get(id)
      setIncident(inc)

      // Fetch available sub-resources in parallel — ignore 404s (not yet available)
      const [u, c, d, p, o] = await Promise.allSettled([
        UnderstandingApi.get(id),
        ContextApi.get(id),
        DecisionApi.get(id),
        PolicyApi.get(id),
        OutcomeApi.getForIncident(id),
      ])
      if (u.status === "fulfilled") setUnderstanding(u.value)
      if (c.status === "fulfilled") setContext(c.value)
      if (d.status === "fulfilled") setDecision(d.value)
      if (p.status === "fulfilled") setPolicy(p.value)
      if (o.status === "fulfilled") setOutcome(o.value)

      // Auto-trigger full AI pipeline for newly reported incidents with no understanding yet
      if (u.status !== "fulfilled") {
        runFullPipeline()
      }
    } catch (e) {
      if (isApiError(e) && e.status === 404) {
        router.push("/app/incidents")
      } else {
        setError(isApiError(e) ? e.message : "Could not load incident from backend.")
      }
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => { fetchIncident() }, [id])

  // Trigger understanding
  const triggerUnderstanding = async () => {
    setActionLoading("understand")
    try {
      const u = await UnderstandingApi.trigger(id)
      setUnderstanding(u)
      await fetchIncident()
    } catch (e) {
      alert(isApiError(e) ? e.message : "Understanding failed")
    } finally { setActionLoading(null) }
  }

  // Trigger context
  const triggerContext = async () => {
    setActionLoading("context")
    try {
      const c = await ContextApi.trigger(id)
      setContext(c)
      await fetchIncident()
    } catch (e) {
      alert(isApiError(e) ? e.message : "Context assembly failed")
    } finally { setActionLoading(null) }
  }

  // Trigger decision
  const triggerDecision = async () => {
    setActionLoading("decision")
    try {
      const d = await DecisionApi.trigger(id)
      setDecision(d)
      await fetchIncident()
    } catch (e) {
      alert(isApiError(e) ? e.message : "Decision evaluation failed")
    } finally { setActionLoading(null) }
  }

  // Trigger policy
  const triggerPolicy = async () => {
    setActionLoading("policy")
    try {
      const p = await PolicyApi.trigger(id)
      setPolicy(p)
      await fetchIncident()
    } catch (e) {
      alert(isApiError(e) ? e.message : "Policy evaluation failed")
    } finally { setActionLoading(null) }
  }

  if (loading) {
    return (
      <div className="flex items-center justify-center h-64">
        <Loader2 className="h-6 w-6 animate-spin text-content-muted mr-3" />
        <span className="text-content-secondary">Loading incident from backend…</span>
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
              <p className="font-medium text-red-800">Could not load incident</p>
              <p className="text-small text-red-600 mt-1">{error}</p>
              <Button variant="outline" size="sm" className="mt-3" onClick={fetchIncident}>Retry</Button>
            </div>
          </div>
        </Card>
      </div>
    )
  }

  if (!incident) return null

  const currentStepIndex = getStepIndex(incident.status)
  const displaySteps = stepMap.map((step, idx) => ({
    ...step,
    stepStatus: idx < currentStepIndex ? "complete" : idx === currentStepIndex ? "current" : "upcoming",
  }))

  return (
    <div className="max-w-7xl mx-auto space-y-8 pb-20">

      {/* Breadcrumb */}
      <nav className="flex items-center text-small text-content-secondary gap-2 mb-4">
        <Link href="/app/incidents" className="hover:text-content-primary transition-colors">Incidents</Link>
        <ChevronRight className="h-4 w-4" />
        <span className="text-content-primary font-medium">{id}</span>
      </nav>

      {/* Header */}
      <div className="flex flex-col md:flex-row md:justify-between md:items-start gap-4 pb-6 border-b border-border">
        <div>
          <div className="flex items-center gap-3 mb-1">
            <span className="font-mono text-small text-content-secondary">{id}</span>
            <span className={`text-xs font-medium px-2 py-0.5 rounded-full ${statusColor(incident.status)}`}>
              {incident.status.replace(/_/g, " ")}
            </span>
            {incident.priority && (
              <span className="text-xs font-medium px-2 py-0.5 rounded-full bg-red-100 text-red-800">
                {incident.priority}
              </span>
            )}
          </div>
          <h1 className="text-h1 font-semibold text-content-primary">{incident.signal}</h1>
          <p className="text-small text-content-secondary mt-1">
            Reported by {incident.reporter_name} · {new Date(incident.created_at).toLocaleString()}
          </p>
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <Button size="sm" onClick={runFullPipeline} disabled={actionLoading === "pipeline"}>
            {actionLoading === "pipeline" ? <Loader2 className="h-4 w-4 animate-spin mr-2" /> : <Settings2 className="h-4 w-4 mr-2" />}
            Run AI Pipeline
          </Button>
          <Button variant="outline" size="sm" onClick={fetchIncident}>
            <RefreshCw className="h-4 w-4 mr-2" /> Refresh
          </Button>
          <Button variant="outline" size="sm" asChild>
            <Link href={`/app/incidents/${id}/replay`}>
              <History className="h-4 w-4 mr-2" /> Replay
            </Link>
          </Button>
        </div>
      </div>

      {/* Progress Steps */}
      <div>
        <h2 className="text-small font-semibold text-content-secondary mb-4">LIFECYCLE</h2>
        <div className="flex items-center gap-0 overflow-x-auto pb-2">
          {displaySteps.map((step, idx) => (
            <div key={step.id} className="flex items-center shrink-0">
              <div className={`flex items-center gap-2 px-3 py-1.5 rounded-full text-small font-medium transition-colors ${
                step.stepStatus === "complete"
                  ? "bg-green-100 text-green-800"
                  : step.stepStatus === "current"
                    ? "bg-brand-green-soft text-brand-green-dark ring-2 ring-brand-green/30"
                    : "text-content-muted"
              }`}>
                {step.stepStatus === "complete" && <Check className="h-3.5 w-3.5" />}
                {step.name}
              </div>
              {idx < displaySteps.length - 1 && (
                <ChevronRight className="h-4 w-4 text-content-muted shrink-0 mx-1" />
              )}
            </div>
          ))}
        </div>
      </div>

      {/* Main Grid */}
      <div className="grid md:grid-cols-2 gap-6">

        {/* Understanding Card */}
        <Card className="shadow-none border-border">
          <div className="p-6 pb-4 border-b border-border flex justify-between items-center">
            <h3 className="font-semibold flex items-center gap-2">
              <Settings2 className="h-5 w-5 text-content-muted" /> Understanding
            </h3>
            {!understanding && incident.status === "NEW" && (
              <Button size="sm" onClick={triggerUnderstanding} disabled={actionLoading === "understand"}>
                {actionLoading === "understand" ? <Loader2 className="h-4 w-4 animate-spin" /> : "Run"}
              </Button>
            )}
          </div>
          <CardContent className="p-6">
            {understanding ? (
              <div className="space-y-3 text-small">
                <Row label="Location" value={understanding.extracted_location} />
                <Row label="Asset" value={understanding.extracted_asset} />
                <Row label="Issue" value={understanding.extracted_issue} />
                <Row label="Category" value={understanding.extracted_category} />
                <Row label="Language" value={understanding.language_detected} />
                <Row label="Confidence" value={understanding.confidence_score ? `${Math.round(understanding.confidence_score * 100)}%` : undefined} />
                <div className="pt-2 flex items-center gap-2">
                  <span className="text-caption font-mono bg-surface px-2 py-0.5 rounded text-content-muted">
                    {understanding.ai_mode}
                  </span>
                </div>
              </div>
            ) : (
              <p className="text-small text-content-muted">
                {incident.status === "NEW"
                  ? "Understanding not yet triggered. Click Run to start Gemini analysis."
                  : "Awaiting understanding data from backend."}
              </p>
            )}
          </CardContent>
        </Card>

        {/* Context Card */}
        <Card className="shadow-none border-border">
          <div className="p-6 pb-4 border-b border-border flex justify-between items-center">
            <h3 className="font-semibold flex items-center gap-2">
              <MapPin className="h-5 w-5 text-content-muted" /> Operational Context
            </h3>
            {!context && understanding && (
              <Button size="sm" onClick={triggerContext} disabled={actionLoading === "context"}>
                {actionLoading === "context" ? <Loader2 className="h-4 w-4 animate-spin" /> : "Assemble"}
              </Button>
            )}
          </div>
          <CardContent className="p-6">
            {context ? (
              <div className="space-y-3 text-small">
                {context.location && (
                  <div>
                    <p className="text-caption font-medium text-content-secondary uppercase mb-1">Location</p>
                    <p>{[context.location.building, context.location.floor, context.location.room].filter(Boolean).join(" · ")}</p>
                  </div>
                )}
                {context.asset && (
                  <div>
                    <p className="text-caption font-medium text-content-secondary uppercase mb-1">Asset</p>
                    <p>{context.asset.name} ({context.asset.asset_type}) — {context.asset.status}</p>
                  </div>
                )}
                {context.asset_history && context.asset_history.length > 0 && (
                  <div>
                    <p className="text-caption font-medium text-content-secondary uppercase mb-1">Asset History</p>
                    <ul className="space-y-1">
                      {context.asset_history.slice(0, 3).map(h => (
                        <li key={h.id} className="text-content-muted">
                          {h.id}: {h.signal.slice(0, 50)}… ({h.status})
                        </li>
                      ))}
                    </ul>
                  </div>
                )}
                {context.relevant_procedures && context.relevant_procedures.length > 0 && (
                  <div>
                    <p className="text-caption font-medium text-content-secondary uppercase mb-1">Procedures</p>
                    <ul className="list-disc list-inside space-y-1 text-content-muted">
                      {context.relevant_procedures.map((p, i) => <li key={i}>{p}</li>)}
                    </ul>
                  </div>
                )}
              </div>
            ) : (
              <p className="text-small text-content-muted">
                {understanding ? "Context not yet assembled. Click Assemble." : "Requires Understanding first."}
              </p>
            )}
          </CardContent>
        </Card>

        {/* Decision Card */}
        <Card className="shadow-none border-border">
          <div className="p-6 pb-4 border-b border-border flex justify-between items-center">
            <h3 className="font-semibold flex items-center gap-2">
              <User className="h-5 w-5 text-content-muted" /> Laya Decision
            </h3>
            {!decision && context && (
              <Button size="sm" onClick={triggerDecision} disabled={actionLoading === "decision"}>
                {actionLoading === "decision" ? <Loader2 className="h-4 w-4 animate-spin" /> : "Evaluate"}
              </Button>
            )}
          </div>
          <CardContent className="p-6">
            {decision ? (
              <div className="space-y-3 text-small">
                <Row label="Priority" value={decision.recommended_priority} />
                <Row label="Team" value={decision.recommended_team_id} />
                <Row label="Technician" value={decision.recommended_technician_id} />
                <Row label="Confidence" value={`${Math.round(decision.confidence_score * 100)}%`} />
                <Row label="Approval Required" value={decision.approval_required ? "Yes" : "No"} />
                <Row label="Escalation" value={decision.escalation_required ? "Yes" : "No"} />
                {decision.rationale && (
                  <div>
                    <p className="text-caption font-medium text-content-secondary uppercase mb-1">Rationale</p>
                    <p className="text-content-muted">{decision.rationale}</p>
                  </div>
                )}
                <span className="text-caption font-mono bg-surface px-2 py-0.5 rounded text-content-muted">{decision.ai_mode}</span>
              </div>
            ) : (
              <p className="text-small text-content-muted">
                {context ? "Decision not yet evaluated. Click Evaluate." : "Requires Context first."}
              </p>
            )}
          </CardContent>
        </Card>

        {/* Policy Card */}
        <Card className="shadow-none border-border">
          <div className="p-6 pb-4 border-b border-border flex justify-between items-center">
            <h3 className="font-semibold flex items-center gap-2">
              <FileText className="h-5 w-5 text-content-muted" /> Policy Gate
            </h3>
            {!policy && decision && (
              <Button size="sm" onClick={triggerPolicy} disabled={actionLoading === "policy"}>
                {actionLoading === "policy" ? <Loader2 className="h-4 w-4 animate-spin" /> : "Evaluate Policy"}
              </Button>
            )}
          </div>
          <CardContent className="p-6">
            {policy ? (
              <div className="space-y-3 text-small">
                <div className="flex items-center gap-2">
                  <span className={`font-semibold text-body px-2 py-0.5 rounded ${
                    (policy.result === "APPROVED" || policy.result === "ALLOW") ? "bg-green-100 text-green-800"
                    : policy.result === "REQUIRES_APPROVAL" ? "bg-yellow-100 text-yellow-800"
                    : "bg-red-100 text-red-800"
                  }`}>
                    {(policy.result || "APPROVED").replace(/_/g, " ")}
                  </span>
                </div>
                <Row label="Rule Matched" value={policy.rule_matched} />
                <Row label="Required Authority" value={policy.required_authority} />
                {policy.rule_trace && policy.rule_trace.length > 0 && (
                  <div>
                    <p className="text-caption font-medium text-content-secondary uppercase mb-1">Rule Trace</p>
                    <ul className="list-disc list-inside space-y-1 text-content-muted">
                      {policy.rule_trace.map((t: any, i: number) => (
                        <li key={i}>
                          {typeof t === "string" ? t : `${t.rule_id || "RULE"}: ${t.description || "Evaluated"} (${t.matched ? "MATCHED" : "PASSED"})`}
                        </li>
                      ))}
                    </ul>
                  </div>
                )}
              </div>
            ) : (
              <p className="text-small text-content-muted">
                {decision ? "Policy not yet evaluated. Click Evaluate Policy." : "Requires Decision first."}
              </p>
            )}
          </CardContent>
        </Card>

        {/* Outcome Card (if exists) */}
        {outcome && (
          <Card className="shadow-none border-border md:col-span-2">
            <div className="p-6 pb-4 border-b border-border">
              <h3 className="font-semibold flex items-center gap-2">
                <Check className="h-5 w-5 text-green-600" /> Outcome
              </h3>
            </div>
            <CardContent className="p-6">
              <div className="grid sm:grid-cols-3 gap-4 text-small">
                <Row label="Resolution" value={outcome.resolution_type} />
                <Row label="Verified By" value={outcome.verified_by} />
                <Row label="Rework Count" value={String(outcome.rework_count)} />
                {outcome.summary && <div className="sm:col-span-3"><Row label="Summary" value={outcome.summary} /></div>}
              </div>
            </CardContent>
          </Card>
        )}
      </div>

      {/* Quick Links */}
      <div className="flex flex-wrap gap-3 pt-4 border-t border-border">
        <Button variant="outline" asChild>
          <Link href={`/app/incidents/${id}/replay`}>
            <History className="h-4 w-4 mr-2" /> Audit Replay
          </Link>
        </Button>
        <Button variant="outline" asChild>
          <Link href={`/app/incidents/${id}/understanding`}>
            <Settings2 className="h-4 w-4 mr-2" /> Understanding Detail
          </Link>
        </Button>
        <Button variant="outline" asChild>
          <Link href={`/app/incidents/${id}/context`}>
            <MapPin className="h-4 w-4 mr-2" /> Context Detail
          </Link>
        </Button>
        <Button variant="outline" asChild>
          <Link href={`/app/incidents/${id}/decision`}>
            <User className="h-4 w-4 mr-2" /> Decision Detail
          </Link>
        </Button>
        <Button variant="outline" asChild>
          <Link href={`/app/incidents/${id}/verification`}>
            <AlertCircle className="h-4 w-4 mr-2" /> Verification
          </Link>
        </Button>
      </div>
    </div>
  )
}

// Helper: key-value row
function Row({ label, value }: { label: string; value?: string | null }) {
  if (!value) return null
  return (
    <div className="flex gap-2">
      <span className="text-content-secondary shrink-0 w-28">{label}:</span>
      <span className="font-medium">{value}</span>
    </div>
  )
}
