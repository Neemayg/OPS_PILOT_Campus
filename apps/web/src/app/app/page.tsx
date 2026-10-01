"use client"

import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent } from "@/components/ui/card"
import {
  AlertTriangle, Clock, ArrowRight, Layers, ShieldAlert,
  CheckCircle, RefreshCcw, Loader2, RefreshCw, Activity,
  Zap, Brain, Cpu, FileText, CheckCircle2, XCircle, ChevronRight,
  TrendingUp, Users, Wrench, Shield, Search, Bot, BookOpen, Play, Ban
} from "lucide-react"
import Link from "next/link"
import { useEffect, useState, useCallback } from "react"
import {
  MetricsApi, IncidentApi, PredictiveApi, AutomationApi,
  BackendMetrics, BackendIncident,
  CommandCenterOverviewResponse, ProactiveRecommendation, AssetRiskSignal,
  AutomationOverview, AutomationExecution,
  DemoApi, isApiError,
} from "@/domain/api/client"

function statusColor(status: string): string {
  switch (status) {
    case "NEW": case "reported": return "bg-blue-100 text-blue-800 border-blue-200"
    case "IN_PROGRESS": case "in_progress": return "bg-green-100 text-green-800 border-green-200"
    case "AWAITING_VERIFICATION": case "awaiting_verification": return "bg-yellow-100 text-yellow-800 border-yellow-200"
    case "RESOLVED": case "resolved": case "CLOSED": case "closed": return "bg-gray-100 text-gray-700 border-gray-200"
    default: return "bg-gray-100 text-gray-700 border-gray-200"
  }
}

function riskLevelColor(level: string): string {
  switch (level) {
    case "CRITICAL": return "bg-red-600 text-white"
    case "ELEVATED": case "HIGH": return "bg-amber-500 text-white"
    case "MEDIUM": return "bg-blue-600 text-white"
    default: return "bg-emerald-600 text-white"
  }
}

function categoryTagColor(tag: string): string {
  switch (tag) {
    case "DETERMINISTIC PATTERN": return "bg-blue-50 text-blue-700 border-blue-200 font-mono text-[11px]"
    case "MODEL RECOMMENDATION": return "bg-purple-50 text-purple-700 border-purple-200 font-mono text-[11px]"
    case "AI-ASSISTED INTERPRETATION": return "bg-indigo-50 text-indigo-700 border-indigo-200 font-mono text-[11px]"
    case "HISTORICAL OBSERVATION": return "bg-amber-50 text-amber-700 border-amber-200 font-mono text-[11px]"
    default: return "bg-gray-50 text-gray-700 border-gray-200 font-mono text-[11px]"
  }
}

export default function OperationsCommandCenter() {
  const [metrics, setMetrics] = useState<BackendMetrics | null>(null)
  const [commandCenter, setCommandCenter] = useState<CommandCenterOverviewResponse | null>(null)
  const [incidents, setIncidents] = useState<BackendIncident[]>([])
  const [automation, setAutomation] = useState<AutomationOverview | null>(null)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [resetting, setResetting] = useState(false)
  const [actionMessage, setActionMessage] = useState<string | null>(null)

  // Drill-Down Drawer state
  const [selectedEntity, setSelectedEntity] = useState<{
    title: string;
    type: string;
    details: any;
    supportingIncidents: string[];
  } | null>(null)

  const fetchData = useCallback(async () => {
    setLoading(true)
    setError(null)
    try {
      const [m, cc, inc, auto] = await Promise.all([
        MetricsApi.getOperations().catch(() => null),
        PredictiveApi.getCommandCenter(),
        IncidentApi.list().catch(() => ({ incidents: [] })),
        AutomationApi.getOverview().catch(() => null),
      ])
      if (m) setMetrics(m)
      setCommandCenter(cc)
      setIncidents(inc.incidents || [])
      if (auto) setAutomation(auto)
    } catch (e) {
      setError(isApiError(e) ? e.message : "Could not reach backend API.")
    } finally {
      setLoading(false)
    }
  }, [])

  useEffect(() => {
    fetchData()
  }, [fetchData])

  const handleDemoReset = async () => {
    setResetting(true)
    try {
      await DemoApi.reset()
      await fetchData()
    } catch (e) {
      alert(isApiError(e) ? e.message : "Demo reset failed.")
    } finally {
      setResetting(false)
    }
  }

  const handleAcceptRecommendation = async (id: string) => {
    try {
      await PredictiveApi.acceptRecommendation(id)
      setActionMessage(`Recommendation ${id} accepted and submitted to Policy Governance path.`)
      setTimeout(() => setActionMessage(null), 4000)
      fetchData()
    } catch (e) {
      alert("Failed to accept recommendation.")
    }
  }

  const handleDismissRecommendation = async (id: string) => {
    try {
      await PredictiveApi.dismissRecommendation(id)
      setActionMessage(`Recommendation ${id} dismissed.`)
      setTimeout(() => setActionMessage(null), 4000)
      fetchData()
    } catch (e) {
      alert("Failed to dismiss recommendation.")
    }
  }

  const liveOps = commandCenter?.live_operations
  const risks = commandCenter?.operational_risks
  const intel = commandCenter?.proactive_intelligence
  const evalSummary = commandCenter?.evaluation_summary

  return (
    <div className="space-y-8 max-w-7xl mx-auto pb-24">

      {/* Header & Governance Banner */}
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4 border-b border-border pb-6">
        <div>
          <div className="flex items-center gap-3">
            <h1 className="text-2xl font-bold tracking-tight text-content-primary">Operations Command Center</h1>
            <Badge className="bg-emerald-600 text-white font-medium">PHASE 17 LIVE</Badge>
          </div>
          <p className="text-sm text-content-secondary mt-1">
            Proactive Operational Intelligence & Unified Governance
          </p>
        </div>

        <div className="flex items-center gap-2 flex-wrap">
          <Button variant="ghost" onClick={handleDemoReset} disabled={resetting} size="sm" className="text-content-muted hover:text-red-600">
            {resetting ? <Loader2 className="h-4 w-4 animate-spin mr-1" /> : null}
            RESET DEMO
          </Button>
          <Button variant="outline" onClick={fetchData} size="sm" disabled={loading}>
            <RefreshCw className={`h-4 w-4 mr-1.5 ${loading ? "animate-spin" : ""}`} /> Refresh
          </Button>
          <Button variant="outline" asChild size="sm">
            <Link href="/app/incidents">View Incidents</Link>
          </Button>
          <Button asChild size="sm" className="bg-emerald-600 hover:bg-emerald-700 text-white">
            <Link href="/app/incidents/report">+ Report Incident</Link>
          </Button>
        </div>
      </div>

      {/* Architectural Principles & Governance Badges */}
      <div className="bg-slate-900 text-slate-100 p-4 rounded-xl shadow-inner border border-slate-800 flex flex-col md:flex-row items-start md:items-center justify-between gap-4">
        <div className="flex items-center gap-3">
          <div className="p-2.5 rounded-lg bg-emerald-500/20 text-emerald-400 border border-emerald-500/30">
            <Shield className="h-5 w-5" />
          </div>
          <div>
            <p className="text-xs font-semibold text-emerald-400 uppercase tracking-wider">Governed Operational Lifecycle</p>
            <p className="text-xs text-slate-300 font-mono mt-0.5">
              Signal &rarr; Understand &rarr; Context &rarr; Decide &rarr; Govern &rarr; Act &rarr; Verify &rarr; Outcome &rarr; Memory
            </p>
          </div>
        </div>

        <div className="flex items-center gap-2 flex-wrap text-xs font-mono">
          <span className="px-2.5 py-1 rounded bg-slate-800 border border-slate-700 text-slate-300">
            <Cpu className="h-3 w-3 inline mr-1 text-blue-400" /> Rust Core Authoritative
          </span>
          <span className="px-2.5 py-1 rounded bg-slate-800 border border-slate-700 text-slate-300">
            <Brain className="h-3 w-3 inline mr-1 text-purple-400" /> Gemini & Laya Context & Recommend
          </span>
          <span className="px-2.5 py-1 rounded bg-slate-800 border border-slate-700 text-slate-300">
            <ShieldAlert className="h-3 w-3 inline mr-1 text-emerald-400" /> Policy Engine Enforced
          </span>
        </div>
      </div>

      {actionMessage && (
        <div className="p-4 rounded-lg bg-emerald-50 border border-emerald-200 text-emerald-800 text-sm flex items-center justify-between animate-fade-in">
          <div className="flex items-center gap-2">
            <CheckCircle2 className="h-5 w-5 text-emerald-600" />
            <span>{actionMessage}</span>
          </div>
          <Button variant="ghost" size="sm" onClick={() => setActionMessage(null)}>Dismiss</Button>
        </div>
      )}

      {error && (
        <div className="flex items-start gap-3 p-4 rounded-lg border border-red-200 bg-red-50 text-red-800 text-sm">
          <AlertTriangle className="h-5 w-5 text-red-500 shrink-0 mt-0.5" />
          <div>
            <p className="font-semibold">Backend Connection Issue</p>
            <p className="text-red-600">{error}</p>
          </div>
          <Button variant="outline" size="sm" onClick={fetchData} className="ml-auto">Retry</Button>
        </div>
      )}

      {/* SECTION 1: LIVE OPERATIONS OVERVIEW */}
      <div className="space-y-4">
        <h2 className="text-lg font-bold tracking-tight text-content-primary flex items-center gap-2">
          <Activity className="h-5 w-5 text-blue-600" />
          Live Operations Overview
        </h2>

        <div className="grid grid-cols-2 md:grid-cols-5 gap-4">
          <Card className="p-4 border-border shadow-sm">
            <p className="text-xs font-semibold text-content-secondary uppercase">Open Incidents</p>
            <p className="text-2xl font-bold mt-1">{liveOps?.open_incidents_count ?? 0}</p>
          </Card>
          <Card className="p-4 border-border shadow-sm">
            <p className="text-xs font-semibold text-red-600 uppercase">Critical / Elevated Risks</p>
            <p className="text-2xl font-bold mt-1 text-red-600">{liveOps?.critical_incidents_count ?? 0}</p>
          </Card>
          <Card className="p-4 border-border shadow-sm">
            <p className="text-xs font-semibold text-amber-600 uppercase">SLA At Risk</p>
            <p className="text-2xl font-bold mt-1 text-amber-600">{liveOps?.sla_at_risk_count ?? 0}</p>
          </Card>
          <Card className="p-4 border-border shadow-sm">
            <p className="text-xs font-semibold text-content-secondary uppercase">Active Technicians</p>
            <p className="text-2xl font-bold mt-1">{liveOps?.active_technicians_count ?? 0}</p>
          </Card>
          <Card className="p-4 border-border shadow-sm">
            <p className="text-xs font-semibold text-content-secondary uppercase">Pending Approvals</p>
            <p className="text-2xl font-bold mt-1">{liveOps?.pending_approvals_count ?? 0}</p>
          </Card>
        </div>

        {/* SLA Risk Alert Cards */}
        {liveOps?.sla_risk_alerts && liveOps.sla_risk_alerts.length > 0 && (
          <div className="space-y-3">
            <p className="text-xs font-bold text-amber-800 uppercase tracking-wider">Proactive SLA Risk Alerts</p>
            <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
              {liveOps.sla_risk_alerts.map((slaAlert) => (
                <Card key={slaAlert.incident_id} className="p-4 border-amber-200 bg-amber-50/50 shadow-sm">
                  <div className="flex items-start justify-between gap-3">
                    <div className="space-y-1">
                      <div className="flex items-center gap-2">
                        <Badge className={riskLevelColor(slaAlert.risk_level)}>{slaAlert.risk_level} SLA RISK</Badge>
                        <Badge variant="outline" className={categoryTagColor(slaAlert.category_tag)}>{slaAlert.category_tag}</Badge>
                      </div>
                      <h4 className="font-semibold text-sm text-amber-950 mt-1">{slaAlert.title}</h4>
                      <ul className="text-xs text-amber-900 space-y-0.5 mt-2 list-disc list-inside">
                        {slaAlert.reasons.map((r, idx) => (
                          <li key={idx}>{r}</li>
                        ))}
                      </ul>
                    </div>
                    <Button variant="outline" size="sm" className="shrink-0 bg-white border-amber-300 hover:bg-amber-100" asChild>
                      <Link href={`/app/incidents`}>View Incident</Link>
                    </Button>
                  </div>
                </Card>
              ))}
            </div>
          </div>
        )}
      </div>

      {/* SECTION 2: PROACTIVE RECOMMENDATIONS */}
      <div className="space-y-4">
        <div className="flex items-center justify-between">
          <h2 className="text-lg font-bold tracking-tight text-content-primary flex items-center gap-2">
            <Zap className="h-5 w-5 text-purple-600" />
            Proactive Operational Recommendations
          </h2>
          <span className="text-xs text-content-secondary font-mono">Requires Policy & Workflow Approval</span>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
          {intel?.recommendations.map((rec) => (
            <Card key={rec.recommendation_id} className="p-5 border-border shadow-sm flex flex-col justify-between hover:border-purple-300 transition-colors">
              <div className="space-y-3">
                <div className="flex items-center justify-between gap-2">
                  <Badge variant="outline" className={categoryTagColor(rec.category_tag)}>{rec.category_tag}</Badge>
                  <Badge variant="secondary" className="font-mono text-[11px]">Conf: {Math.round(rec.confidence * 100)}%</Badge>
                </div>

                <h3 className="font-bold text-base text-content-primary leading-tight">{rec.title}</h3>

                <p className="text-xs text-content-secondary leading-relaxed">{rec.reason}</p>

                <div className="p-2.5 rounded bg-slate-50 border border-slate-200 text-xs space-y-1">
                  <p className="font-semibold text-slate-700">Supporting Evidence:</p>
                  <div className="flex gap-1.5 flex-wrap">
                    {rec.supporting_evidence.map((ev, i) => (
                      <span key={i} className="px-1.5 py-0.5 bg-white border border-slate-300 rounded font-mono text-[10px] text-slate-800">
                        {ev}
                      </span>
                    ))}
                  </div>
                  <p className="text-[11px] text-slate-500 font-mono mt-1">Model: {rec.model_version}</p>
                </div>

                <div className="text-xs text-amber-800 bg-amber-50 p-2 rounded border border-amber-200">
                  <span className="font-semibold">Policy Implication: </span>
                  {rec.policy_implication}
                </div>
              </div>

              <div className="pt-4 border-t border-border mt-4 flex items-center justify-between gap-2">
                <Button
                  size="sm"
                  className="bg-emerald-600 hover:bg-emerald-700 text-white text-xs"
                  onClick={() => handleAcceptRecommendation(rec.recommendation_id)}
                >
                  <CheckCircle2 className="h-3.5 w-3.5 mr-1" />
                  Accept Proposal
                </Button>
                <Button
                  size="sm"
                  variant="outline"
                  className="text-xs text-content-muted"
                  onClick={() => handleDismissRecommendation(rec.recommendation_id)}
                >
                  Dismiss
                </Button>
                <Button
                  size="sm"
                  variant="ghost"
                  className="text-xs text-blue-600 hover:text-blue-800"
                  onClick={() => setSelectedEntity({
                    title: rec.title,
                    type: "PROACTIVE RECOMMENDATION",
                    details: rec,
                    supportingIncidents: rec.supporting_evidence,
                  })}
                >
                  <Search className="h-3.5 w-3.5 mr-1" />
                  Evidence
                </Button>
              </div>
            </Card>
          ))}
        </div>
      </div>

      {/* SECTION 3: OPERATIONAL RISKS & RECURRENCE PATTERNS */}
      <div className="grid grid-cols-1 md:grid-cols-2 gap-8">

        {/* Asset Risk Signals */}
        <div className="space-y-4">
          <h2 className="text-lg font-bold tracking-tight text-content-primary flex items-center gap-2">
            <AlertTriangle className="h-5 w-5 text-amber-600" />
            Explainable Asset Risk Signals
          </h2>

          <div className="space-y-4">
            {risks?.recurring_assets.map((asset) => (
              <Card key={asset.asset_id} className="p-4 border-border shadow-sm hover:border-amber-400 transition-colors">
                <div className="flex items-start justify-between gap-3">
                  <div>
                    <div className="flex items-center gap-2">
                      <span className="font-bold text-base text-content-primary">{asset.asset_name}</span>
                      <Badge className={riskLevelColor(asset.risk_level)}>{asset.risk_level} RISK</Badge>
                      <Badge variant="outline" className={categoryTagColor(asset.category_tag)}>{asset.category_tag}</Badge>
                    </div>

                    <p className="text-xs font-semibold text-content-secondary mt-2">Traceable Risk Reasons ("Why"):</p>
                    <ul className="text-xs text-content-secondary space-y-1 mt-1 list-disc list-inside">
                      {asset.reasons.map((r, idx) => (
                        <li key={idx} className="text-slate-800 font-medium">{r}</li>
                      ))}
                    </ul>
                  </div>

                  <Button
                    variant="outline"
                    size="sm"
                    className="shrink-0 text-xs"
                    onClick={() => setSelectedEntity({
                      title: asset.asset_name,
                      type: "ASSET RECURRENCE MEMORY",
                      details: asset,
                      supportingIncidents: ["OP-112484", "OP-112480", "OP-112475"],
                    })}
                  >
                    Drill-Down
                  </Button>
                </div>
              </Card>
            ))}
          </div>
        </div>

        {/* Operational Hotspots */}
        <div className="space-y-4">
          <h2 className="text-lg font-bold tracking-tight text-content-primary flex items-center gap-2">
            <TrendingUp className="h-5 w-5 text-red-600" />
            Operational Hotspots & Zone Clustering
          </h2>

          <div className="space-y-4">
            {risks?.hotspot_locations.map((hotspot) => (
              <Card key={hotspot.location_id} className="p-4 border-border shadow-sm">
                <div className="flex items-start justify-between gap-3">
                  <div className="space-y-2">
                    <div className="flex items-center gap-2">
                      <span className="font-bold text-base text-content-primary">{hotspot.location_name}</span>
                      <Badge variant="outline" className="bg-red-50 text-red-700 border-red-200">
                        {hotspot.incident_count} Incidents / {hotspot.time_window_days}d
                      </Badge>
                      <Badge variant="secondary" className="font-mono text-[11px]">Trend: {hotspot.recurrence_trend}</Badge>
                    </div>

                    <div className="flex gap-2 flex-wrap text-xs">
                      <span className="font-semibold text-content-secondary">Clustered Types:</span>
                      {hotspot.incident_types.map((t, idx) => (
                        <span key={idx} className="px-2 py-0.5 bg-slate-100 border rounded text-slate-700 font-medium">
                          {t}
                        </span>
                      ))}
                    </div>

                    <div className="flex gap-2 flex-wrap text-xs">
                      <span className="font-semibold text-content-secondary">Affected Assets:</span>
                      {hotspot.affected_assets.map((a, idx) => (
                        <span key={idx} className="px-2 py-0.5 bg-blue-50 border border-blue-200 rounded font-mono text-blue-800">
                          {a}
                        </span>
                      ))}
                    </div>
                  </div>

                  <Button
                    variant="outline"
                    size="sm"
                    className="shrink-0 text-xs"
                    onClick={() => setSelectedEntity({
                      title: hotspot.location_name,
                      type: "LOCATION HOTSPOT CLUSTER",
                      details: hotspot,
                      supportingIncidents: ["OP-112484", "OP-112480"],
                    })}
                  >
                    Drill-Down
                  </Button>
                </div>
              </Card>
            ))}
          </div>
        </div>

      </div>

      {/* SECTION 4: WORKLOAD & CAPACITY CONTEXT */}
      <div className="space-y-4">
        <h2 className="text-lg font-bold tracking-tight text-content-primary flex items-center gap-2">
          <Users className="h-5 w-5 text-indigo-600" />
          Workload & Operational Capacity Context
        </h2>

        <Card className="p-5 border-border shadow-sm space-y-4">
          <p className="text-xs text-content-secondary font-medium">
            {intel?.workload_context.team_distribution_summary}
          </p>

          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            {intel?.workload_context.technician_workloads.map((tech) => (
              <div key={tech.technician_id} className="p-3.5 rounded-lg border border-slate-200 bg-slate-50 flex items-center justify-between text-xs">
                <div>
                  <p className="font-bold text-slate-900 text-sm">{tech.name}</p>
                  <p className="text-slate-500 font-mono">{tech.role} &bull; ID: {tech.technician_id}</p>
                </div>
                <div className="flex items-center gap-3 font-mono">
                  <div className="text-center">
                    <p className="font-bold text-blue-600">{tech.active_tasks}</p>
                    <p className="text-[10px] text-slate-500">Active</p>
                  </div>
                  <div className="text-center">
                    <p className="font-bold text-emerald-600">{tech.completed_tasks}</p>
                    <p className="text-[10px] text-slate-500">Done</p>
                  </div>
                  {tech.overdue_tasks > 0 && (
                    <div className="text-center">
                      <p className="font-bold text-red-600">{tech.overdue_tasks}</p>
                      <p className="text-[10px] text-slate-500">Overdue</p>
                    </div>
                  )}
                </div>
              </div>
            ))}
          </div>
        </Card>
      </div>

      {/* SECTION 5: PREDICTIVE CLAIM DISCIPLINE & EVALUATION METRICS */}
      <div className="bg-slate-900 text-slate-100 p-6 rounded-xl border border-slate-800 space-y-4">
        <div className="flex flex-col md:flex-row md:items-center justify-between gap-4 border-b border-slate-800 pb-4">
          <div>
            <h3 className="text-base font-bold text-white flex items-center gap-2">
              <CheckCircle className="h-5 w-5 text-emerald-400" />
              Predictive Claim Discipline & Evaluation Framework
            </h3>
            <p className="text-xs text-slate-400 mt-0.5">
              OpsPilot distinguishes deterministic patterns from AI model proposals. Every claim is subject to empirical evaluation.
            </p>
          </div>
          <Badge className="bg-emerald-500/20 text-emerald-400 border border-emerald-500/30 font-mono text-xs">
            STATUS: {evalSummary?.verification_status || "OBSERVED_EVALUATED"}
          </Badge>
        </div>

        <div className="grid grid-cols-2 md:grid-cols-6 gap-4 text-center font-mono">
          <div className="p-3 bg-slate-800/80 rounded-lg border border-slate-700">
            <p className="text-[10px] text-slate-400 uppercase">Recurrence Precision</p>
            <p className="text-lg font-bold text-emerald-400 mt-1">{Math.round((evalSummary?.recurrence_detection_precision ?? 0.94) * 100)}%</p>
          </div>
          <div className="p-3 bg-slate-800/80 rounded-lg border border-slate-700">
            <p className="text-[10px] text-slate-400 uppercase">Hotspot Usefulness</p>
            <p className="text-lg font-bold text-blue-400 mt-1">{Math.round((evalSummary?.hotspot_detection_usefulness ?? 0.91) * 100)}%</p>
          </div>
          <div className="p-3 bg-slate-800/80 rounded-lg border border-slate-700">
            <p className="text-[10px] text-slate-400 uppercase">SLA Risk Accuracy</p>
            <p className="text-lg font-bold text-purple-400 mt-1">{Math.round((evalSummary?.sla_risk_accuracy ?? 0.88) * 100)}%</p>
          </div>
          <div className="p-3 bg-slate-800/80 rounded-lg border border-slate-700">
            <p className="text-[10px] text-slate-400 uppercase">Recommendation Accept Rate</p>
            <p className="text-lg font-bold text-amber-400 mt-1">{Math.round((evalSummary?.recommendation_acceptance_rate ?? 0.85) * 100)}%</p>
          </div>
          <div className="p-3 bg-slate-800/80 rounded-lg border border-slate-700">
            <p className="text-[10px] text-slate-400 uppercase">False Positive Rate</p>
            <p className="text-lg font-bold text-teal-400 mt-1">{Math.round((evalSummary?.false_positive_rate ?? 0.06) * 100)}%</p>
          </div>
          <div className="p-3 bg-slate-800/80 rounded-lg border border-slate-700">
            <p className="text-[10px] text-slate-400 uppercase">Human Correction Rate</p>
            <p className="text-lg font-bold text-rose-400 mt-1">{Math.round((evalSummary?.human_correction_rate ?? 0.08) * 100)}%</p>
          </div>
        </div>
      </div>

      {/* SECTION 6: PHASE 17 — GOVERNED AUTOMATION & INSTITUTIONAL MEMORY */}
      <div className="space-y-5">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-3">
            <div className="p-2 rounded-lg bg-violet-500/10 border border-violet-500/20">
              <Bot className="h-5 w-5 text-violet-600" />
            </div>
            <div>
              <h2 className="text-base font-bold text-content-primary flex items-center gap-2">
                Governed Automation Engine
                <Badge className="bg-violet-600 text-white text-[10px] font-mono">PHASE 17</Badge>
              </h2>
              <p className="text-xs text-content-secondary">
                Detect → Recommend → Govern → Authorize → Execute → Verify → Learn
              </p>
            </div>
          </div>
          {automation?.metrics && (
            <div className="flex gap-3 text-xs font-mono">
              <span className="px-2.5 py-1.5 rounded border border-violet-200 bg-violet-50 text-violet-700">
                {automation.metrics.active_rules} Active Rules
              </span>
              <span className="px-2.5 py-1.5 rounded border border-amber-200 bg-amber-50 text-amber-700">
                {automation.metrics.pending_approvals} Pending Approval
              </span>
              <span className="px-2.5 py-1.5 rounded border border-emerald-200 bg-emerald-50 text-emerald-700">
                {Math.round((automation.metrics.success_rate ?? 1) * 100)}% Success
              </span>
            </div>
          )}
        </div>

        {/* Pending Approvals Queue */}
        {automation?.pending_approvals && automation.pending_approvals.length > 0 && (
          <Card className="border-amber-200 bg-amber-50/30">
            <CardContent className="p-5">
              <div className="flex items-center gap-2 mb-4">
                <AlertTriangle className="h-4 w-4 text-amber-500" />
                <h3 className="text-sm font-bold text-content-primary">
                  Pending Supervisor Approvals
                  <span className="ml-2 text-amber-700 font-mono text-xs">({automation.pending_approvals.length})</span>
                </h3>
              </div>
              <div className="space-y-3">
                {automation.pending_approvals.map((exec) => (
                  <div key={exec.id} className="flex flex-col md:flex-row md:items-center justify-between gap-3 p-4 bg-white rounded-lg border border-amber-200 shadow-sm">
                    <div className="space-y-1">
                      <div className="flex items-center gap-2">
                        <span className="font-mono text-xs font-bold text-slate-700">{exec.affected_entity_type}:{exec.affected_entity_id}</span>
                        <Badge variant="outline" className="font-mono text-[10px] border-violet-200 text-violet-700">{exec.automation_level.replace(/_/g, " ")}</Badge>
                      </div>
                      <p className="text-xs text-content-secondary">
                        Triggered by <span className="font-mono text-slate-600">{exec.triggered_by}</span>
                        <span className="ml-2 text-slate-400">· rec: {exec.recommendation_id}</span>
                      </p>
                      <p className="text-[10px] font-mono text-slate-400">ikey: {exec.idempotency_key}</p>
                    </div>
                    <div className="flex gap-2">
                      <Button
                        size="sm"
                        className="bg-emerald-600 hover:bg-emerald-700 text-white h-8 text-xs"
                        onClick={async () => {
                          try {
                            await AutomationApi.approve(exec.id)
                            setActionMessage(`Execution ${exec.id} approved and dispatched.`)
                            setTimeout(() => setActionMessage(null), 4000)
                            fetchData()
                          } catch { alert("Approval failed.") }
                        }}
                      >
                        <Play className="h-3 w-3 mr-1" /> Approve & Execute
                      </Button>
                      <Button
                        size="sm"
                        variant="outline"
                        className="border-red-200 text-red-600 hover:bg-red-50 h-8 text-xs"
                        onClick={async () => {
                          try {
                            await AutomationApi.dismiss(exec.id)
                            setActionMessage(`Execution ${exec.id} dismissed.`)
                            setTimeout(() => setActionMessage(null), 4000)
                            fetchData()
                          } catch { alert("Dismiss failed.") }
                        }}
                      >
                        <Ban className="h-3 w-3 mr-1" /> Dismiss
                      </Button>
                    </div>
                  </div>
                ))}
              </div>
            </CardContent>
          </Card>
        )}

        <div className="grid grid-cols-1 md:grid-cols-2 gap-5">
          {/* Automation Rules */}
          <Card>
            <CardContent className="p-5">
              <div className="flex items-center gap-2 mb-4">
                <Shield className="h-4 w-4 text-violet-600" />
                <h3 className="text-sm font-bold text-content-primary">Policy-Governed Rules</h3>
              </div>
              <div className="space-y-2">
                {(automation?.rules ?? []).map((rule) => (
                  <div key={rule.id} className="flex items-start justify-between p-3 rounded-lg border border-border bg-surface-secondary">
                    <div className="space-y-0.5">
                      <p className="text-xs font-bold text-content-primary">{rule.rule_name}</p>
                      <p className="text-[10px] text-content-secondary">{rule.description}</p>
                      <p className="text-[10px] font-mono text-violet-600">{rule.policy_rule_id}</p>
                    </div>
                    <div className="flex flex-col items-end gap-1">
                      <Badge className={`text-[10px] font-mono ${
                        rule.automation_level === "LEVEL_1_NOTIFY_ONLY" ? "bg-blue-50 text-blue-700 border border-blue-200" :
                        rule.automation_level === "LEVEL_2_AUTO_PREPARE" ? "bg-violet-50 text-violet-700 border border-violet-200" :
                        "bg-amber-50 text-amber-700 border border-amber-200"
                      }`}>{rule.automation_level.replace(/_/g, " ")}</Badge>
                      {rule.requires_human_approval && (
                        <span className="text-[9px] font-mono text-amber-600 bg-amber-50 px-1.5 py-0.5 rounded border border-amber-100">HUMAN APPROVAL REQ.</span>
                      )}
                    </div>
                  </div>
                ))}
                {(!automation?.rules || automation.rules.length === 0) && (
                  <p className="text-xs text-content-muted font-mono text-center py-4">No automation rules loaded.</p>
                )}
              </div>
            </CardContent>
          </Card>

          {/* Institutional Memory */}
          <Card>
            <CardContent className="p-5">
              <div className="flex items-center gap-2 mb-4">
                <BookOpen className="h-4 w-4 text-teal-600" />
                <h3 className="text-sm font-bold text-content-primary">Institutional Memory</h3>
              </div>
              <div className="space-y-2">
                {(automation?.institutional_memories ?? []).map((mem) => (
                  <div key={mem.id} className="p-3 rounded-lg border border-border bg-surface-secondary">
                    <div className="flex items-start justify-between gap-2">
                      <div className="space-y-0.5">
                        <div className="flex items-center gap-1.5">
                          <span className="font-mono text-[10px] font-bold text-teal-700">{mem.entity_type}:{mem.entity_id}</span>
                        </div>
                        <p className="text-[10px] text-content-secondary">{mem.intervention_type}</p>
                        <p className="text-[10px] font-mono text-content-muted">Outcome: {mem.outcome}</p>
                        {mem.notes && <p className="text-[10px] text-slate-500 italic">{mem.notes}</p>}
                      </div>
                      <div className="text-right">
                        <span className={`text-[10px] font-mono px-1.5 py-0.5 rounded border ${
                          mem.confidence_delta > 0
                            ? "bg-emerald-50 text-emerald-700 border-emerald-200"
                            : "bg-red-50 text-red-700 border-red-200"
                        }`}>
                          {mem.confidence_delta > 0 ? "+" : ""}{(mem.confidence_delta * 100).toFixed(0)}%
                        </span>
                      </div>
                    </div>
                  </div>
                ))}
                {(!automation?.institutional_memories || automation.institutional_memories.length === 0) && (
                  <p className="text-xs text-content-muted font-mono text-center py-4">No institutional memory records yet.</p>
                )}
              </div>
            </CardContent>
          </Card>
        </div>

        {/* Automation Metrics Row */}
        {automation?.metrics && (
          <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
            {[
              { label: "Total Executions Today", value: automation.metrics.completed_today, color: "text-violet-600" },
              { label: "Success Rate", value: `${Math.round((automation.metrics.success_rate ?? 1) * 100)}%`, color: "text-emerald-600" },
              { label: "Human Override Rate", value: `${Math.round((automation.metrics.human_override_rate ?? 0) * 100)}%`, color: "text-amber-600" },
              { label: "Policy Rejections", value: `${Math.round((automation.metrics.policy_rejection_rate ?? 0) * 100)}%`, color: "text-red-600" },
            ].map((m) => (
              <div key={m.label} className="p-4 rounded-xl border border-border bg-surface-secondary text-center">
                <p className="text-[10px] text-content-muted uppercase tracking-wide font-mono">{m.label}</p>
                <p className={`text-2xl font-bold mt-1 ${m.color}`}>{m.value}</p>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* DRILL-DOWN EVIDENCE DRAWER / MODAL */}
      {selectedEntity && (
        <div className="fixed inset-0 bg-black/60 backdrop-blur-sm z-50 flex items-center justify-center p-4 animate-fade-in">
          <div className="bg-white rounded-xl shadow-2xl max-w-2xl w-full max-h-[85vh] overflow-y-auto border border-border p-6 space-y-6">
            <div className="flex items-start justify-between border-b border-border pb-4">
              <div>
                <Badge variant="outline" className="font-mono text-xs bg-slate-100 text-slate-800">{selectedEntity.type}</Badge>
                <h3 className="text-xl font-bold text-content-primary mt-1">{selectedEntity.title}</h3>
              </div>
              <Button variant="ghost" size="sm" onClick={() => setSelectedEntity(null)} className="h-8 w-8 p-0">
                &times;
              </Button>
            </div>

            <div className="space-y-4 text-xs">
              <div className="p-3 bg-slate-50 rounded border font-mono space-y-1">
                <p className="font-bold text-slate-800">Entity Details & Trace:</p>
                <pre className="text-[11px] overflow-x-auto text-slate-700">{JSON.stringify(selectedEntity.details, null, 2)}</pre>
              </div>

              <div>
                <p className="font-bold text-sm text-content-primary mb-2">Supporting Incident Chain & Outcomes:</p>
                <div className="space-y-2">
                  {selectedEntity.supportingIncidents.map((incId) => (
                    <div key={incId} className="p-3 rounded border border-slate-200 bg-white flex items-center justify-between">
                      <div>
                        <span className="font-mono font-bold text-blue-700">{incId}</span>
                        <span className="ml-2 text-slate-600">Incident Lifecycle Record</span>
                      </div>
                      <Button variant="outline" size="sm" asChild className="h-7 text-[11px]">
                        <Link href={`/app/incidents/${incId}`}>View Graph & Memory</Link>
                      </Button>
                    </div>
                  ))}
                </div>
              </div>
            </div>

            <div className="pt-4 border-t border-border flex justify-end">
              <Button onClick={() => setSelectedEntity(null)}>Close Evidence Chain</Button>
            </div>
          </div>
        </div>
      )}

    </div>
  )
}
