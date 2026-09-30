"use client"

import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent } from "@/components/ui/card"
import {
  AlertTriangle, Clock, ArrowRight, Layers,
  CheckCircle, RefreshCcw, Loader2, RefreshCw, Activity,
  Trash2, Eye, EyeOff, RotateCcw
} from "lucide-react"
import Link from "next/link"
import { useEffect, useState, useCallback } from "react"
import {
  MetricsApi, IncidentApi,
  BackendMetrics, BackendIncident,
  DemoApi, isApiError,
} from "@/domain/api/client"

// ------------------------------------------------------------------
// Helpers
// ------------------------------------------------------------------
function kpiValue(
  val: number | undefined | null,
  availability: string | undefined,
  formatter?: (n: number) => string
): string {
  if (availability === "insufficient_data" || val === undefined || val === null) {
    return "—"
  }
  return formatter ? formatter(val) : String(val)
}

function timeAgo(iso: string) {
  const diff = Date.now() - new Date(iso).getTime()
  const mins = Math.floor(diff / 60000)
  if (mins < 1) return "just now"
  if (mins < 60) return `${mins}m ago`
  return `${Math.floor(mins / 60)}h ago`
}

function statusColor(status: string): string {
  switch (status) {
    case "NEW": return "bg-blue-100 text-blue-800"
    case "IN_PROGRESS": return "bg-green-100 text-green-800"
    case "AWAITING_VERIFICATION": return "bg-yellow-100 text-yellow-800"
    case "RESOLVED": case "CLOSED": return "bg-gray-100 text-gray-600"
    default: return "bg-gray-100 text-gray-600"
  }
}

// ------------------------------------------------------------------
// Component
// ------------------------------------------------------------------
export default function AppOverview() {
  const [metrics,   setMetrics]   = useState<BackendMetrics | null>(null)
  const [incidents, setIncidents] = useState<BackendIncident[]>([])
  const [loading,   setLoading]   = useState(true)
  const [error,     setError]     = useState<string | null>(null)
  const [resetting, setResetting] = useState(false)

  const fetchData = useCallback(async () => {
    setLoading(true); setError(null)
    try {
      const [m, inc] = await Promise.all([
        MetricsApi.getOperations(),
        IncidentApi.list(),
      ])
      setMetrics(m)
      setIncidents(inc.incidents || [])
    } catch (e) {
      setError(isApiError(e) ? e.message : "Could not reach backend.")
    } finally { setLoading(false) }
  }, [])

  useEffect(() => { fetchData() }, [fetchData])

  const handleDemoReset = async () => {
    setResetting(true)
    try {
      await DemoApi.reset()
      await fetchData()
    } catch (e) {
      alert(isApiError(e) ? e.message : "Demo reset failed.")
    } finally { setResetting(false) }
  }

  const isInsufficient = metrics?.availability === "insufficient_data"

  // State for dismissed/removed incident IDs
  const [dismissedIds, setDismissedIds] = useState<string[]>([])
  const [showDismissed, setShowDismissed] = useState(false)

  useEffect(() => {
    try {
      const saved = localStorage.getItem("opspilot_dismissed_incidents")
      if (saved) setDismissedIds(JSON.parse(saved))
    } catch { /* storage fallback */ }
  }, [])

  const handleDismissIncident = (id: string, e: React.MouseEvent) => {
    e.preventDefault()
    e.stopPropagation()
    const updated = [...dismissedIds, id]
    setDismissedIds(updated)
    try { localStorage.setItem("opspilot_dismissed_incidents", JSON.stringify(updated)) } catch {}
  }

  const handleRestoreIncident = (id: string, e: React.MouseEvent) => {
    e.preventDefault()
    e.stopPropagation()
    const updated = dismissedIds.filter(i => i !== id)
    setDismissedIds(updated)
    try { localStorage.setItem("opspilot_dismissed_incidents", JSON.stringify(updated)) } catch {}
  }

  const visibleIncidents = incidents.filter(i => showDismissed || !dismissedIds.includes(i.id))

  // Find first active incident for "Attention Required" card (excluding dismissed unless toggled)
  const activeIncident = visibleIncidents.find(i =>
    !["RESOLVED", "CLOSED"].includes(i.status)
  ) || null

  return (
    <div className="space-y-8 max-w-7xl mx-auto pb-20">

      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
        <div>
          <h1 className="text-h1 font-semibold text-content-primary">Operations Overview</h1>
          <p className="text-body text-content-secondary mt-1">What needs attention right now?</p>
        </div>
        <div className="flex items-center gap-3">
          <Button
            variant="ghost"
            onClick={handleDemoReset}
            disabled={resetting}
            className="text-content-muted hover:text-error text-small"
            title="Reset Demo Data via Backend"
          >
            {resetting ? <Loader2 className="h-4 w-4 animate-spin mr-1" /> : null}
            RESET DEMO
          </Button>
          <Button variant="outline" onClick={fetchData} size="sm" disabled={loading}>
            <RefreshCw className={`h-4 w-4 mr-2 ${loading ? "animate-spin" : ""}`} /> Refresh
          </Button>
          <Button variant="outline" asChild>
            <Link href="/app/incidents">View Incidents</Link>
          </Button>
          <Button asChild>
            <Link href="/app/incidents/report">+ Report Incident</Link>
          </Button>
        </div>
      </div>

      {/* Backend unavailable banner */}
      {error && (
        <div className="flex items-start gap-3 p-4 rounded-lg border border-red-200 bg-red-50">
          <AlertTriangle className="h-5 w-5 text-red-500 shrink-0" />
          <div>
            <p className="font-medium text-red-800 text-small">Backend unavailable</p>
            <p className="text-small text-red-600">{error}</p>
          </div>
          <Button variant="outline" size="sm" onClick={fetchData} className="ml-auto shrink-0">Retry</Button>
        </div>
      )}

      {/* Insufficient data notice */}
      {!error && !loading && isInsufficient && (
        <div className="flex items-start gap-3 p-4 rounded-lg border border-yellow-200 bg-yellow-50">
          <Activity className="h-5 w-5 text-yellow-600 shrink-0" />
          <p className="text-small text-yellow-800">
            Backend reports insufficient data for metric calculations.
            Run <code className="bg-yellow-100 px-1 rounded font-mono">opspilot demo</code> to seed data, or complete incidents to generate metrics.
          </p>
        </div>
      )}

      {/* KPI Cards — backend metrics, never fabricated */}
      <div className="grid grid-cols-2 md:grid-cols-5 gap-4">
        <Card className="p-4 shadow-none border-border">
          <p className="text-small font-medium text-content-secondary mb-1">Open</p>
          {loading
            ? <Loader2 className="h-5 w-5 animate-spin text-content-muted" />
            : <p className="text-h2 font-semibold">
                {isInsufficient ? <span className="text-h3 text-content-muted">—</span> : (metrics?.open_incidents ?? "—")}
              </p>
          }
        </Card>

        <Card className="p-4 shadow-none border-border">
          <p className="text-small font-medium text-content-secondary mb-1">Total</p>
          {loading
            ? <Loader2 className="h-5 w-5 animate-spin text-content-muted" />
            : <p className="text-h2 font-semibold">{metrics?.total_incidents ?? "—"}</p>
          }
        </Card>

        <Card className="p-4 shadow-none border-border">
          <p className="text-small font-medium text-content-secondary mb-1">MTTA</p>
          {loading
            ? <Loader2 className="h-5 w-5 animate-spin text-content-muted" />
            : <p className="text-h2 font-semibold">
                {isInsufficient
                  ? <span className="text-h3 text-content-muted">Insufficient data</span>
                  : kpiValue(metrics?.mtta_minutes, metrics?.availability, n => `${Math.round(n)}m`)}
              </p>
          }
        </Card>

        <Card className="p-4 shadow-none border-border">
          <p className="text-small font-medium text-content-secondary mb-1">MTTR</p>
          {loading
            ? <Loader2 className="h-5 w-5 animate-spin text-content-muted" />
            : <p className="text-h2 font-semibold">
                {isInsufficient
                  ? <span className="text-h3 text-content-muted">Insufficient data</span>
                  : kpiValue(metrics?.mttr_minutes, metrics?.availability, n => `${Math.round(n)}m`)}
              </p>
          }
        </Card>

        <Card className="p-4 shadow-none border-border">
          <p className="text-small font-medium text-content-secondary mb-1">Resolved</p>
          {loading
            ? <Loader2 className="h-5 w-5 animate-spin text-content-muted" />
            : <p className="text-h2 font-semibold text-brand-green-dark">
                {metrics?.resolved_incidents ?? "—"}
              </p>
          }
        </Card>
      </div>

      {/* Attention Required */}
      <div className="space-y-4">
        <div className="flex justify-between items-end">
          <h2 className="text-h2 font-semibold">Attention Required</h2>
          <span className="text-small text-content-secondary">
            {loading ? "Loading…" : activeIncident ? "1 incident needs action" : "No immediate actions required"}
          </span>
        </div>

        {loading ? (
          <Card className="p-6 border-border flex items-center justify-center">
            <Loader2 className="h-5 w-5 animate-spin text-content-muted mr-3" />
            <span className="text-content-secondary text-small">Loading from backend…</span>
          </Card>
        ) : activeIncident ? (
          <Card className="p-6 border-border shadow-sm flex flex-col sm:flex-row sm:items-center justify-between gap-6 hover:border-brand-green/30 transition-colors">
            <div className="flex items-start gap-4">
              <div className="bg-warning-surface text-warning p-2 rounded-lg mt-1">
                <AlertTriangle className="h-5 w-5" />
              </div>
              <div>
                <div className="flex items-center gap-2 mb-2">
                  <span className="font-mono text-small text-content-secondary">{activeIncident.id}</span>
                  <span className={`text-xs font-medium px-2 py-0.5 rounded-full ${statusColor(activeIncident.status)}`}>
                    {activeIncident.status.replace(/_/g, " ")}
                  </span>
                </div>
                <h3 className="text-h3 font-semibold mb-2 line-clamp-2">{activeIncident.signal || activeIncident.raw_signal}</h3>
                <div className="flex flex-wrap items-center gap-3 text-small text-content-secondary">
                  <span>Reporter: {activeIncident.reporter_name || activeIncident.reporter_id || "Anonymous"}</span>
                  <span className="flex items-center gap-1">
                    <Clock className="h-4 w-4" /> {timeAgo(activeIncident.created_at)}
                  </span>
                </div>
              </div>
            </div>
            <div className="flex items-center gap-2 shrink-0">
              <Button
                variant="outline"
                size="sm"
                onClick={(e) => handleDismissIncident(activeIncident.id, e)}
                className="text-red-600 border-red-200 hover:bg-red-50 hover:text-red-700"
                title="Remove this incident from feed"
              >
                <Trash2 className="h-4 w-4 mr-1.5" /> Remove
              </Button>
              <Button className="shrink-0" asChild>
                <Link href={`/app/incidents/${activeIncident.id}`}>
                  Open Incident <ArrowRight className="ml-2 h-4 w-4" />
                </Link>
              </Button>
            </div>
          </Card>
        ) : (
          <Card className="p-6 border-border shadow-sm flex items-center justify-center text-content-secondary text-small bg-surface/50">
            {error ? "Backend unavailable." : "No active incidents. Report a new one."}
          </Card>
        )}
      </div>

      {/* Two Column Layout */}
      <div className="grid md:grid-cols-2 gap-6">
        <div className="space-y-6">
          <Card className="shadow-none border-border">
            <div className="p-6 pb-4 border-b border-border flex items-center justify-between">
              <h3 className="font-semibold">Recent Incidents</h3>
              {dismissedIds.length > 0 && (
                <Button
                  variant="ghost"
                  size="sm"
                  onClick={() => setShowDismissed(!showDismissed)}
                  className="text-xs text-content-muted hover:text-content-primary h-7 px-2"
                >
                  {showDismissed ? <EyeOff className="h-3.5 w-3.5 mr-1" /> : <Eye className="h-3.5 w-3.5 mr-1" />}
                  {showDismissed ? "Hide Removed" : `${dismissedIds.length} Hidden`}
                </Button>
              )}
            </div>
            <CardContent className="p-0">
              {loading ? (
                <div className="p-6 flex justify-center">
                  <Loader2 className="h-5 w-5 animate-spin text-content-muted" />
                </div>
              ) : visibleIncidents.length === 0 ? (
                <p className="p-6 text-small text-content-muted">
                  {dismissedIds.length > 0 && !showDismissed
                    ? "All recent incidents removed from view."
                    : "No incidents. Run opspilot demo."}
                </p>
              ) : (
                <ul className="divide-y divide-border">
                  {visibleIncidents.slice(0, 6).map(inc => {
                    const isRemoved = dismissedIds.includes(inc.id)
                    return (
                      <li key={inc.id} className={`p-4 px-6 flex items-center justify-between text-small gap-3 ${isRemoved ? "opacity-60 bg-surface/30" : ""}`}>
                        <div className="flex items-center gap-3 min-w-0 flex-1">
                          <Layers className="h-4 w-4 text-content-muted shrink-0" />
                          <div className="min-w-0 flex-1">
                            <div className="flex items-center gap-2">
                              <Link href={`/app/incidents/${inc.id}`} className="font-mono text-content-secondary hover:text-content-primary">
                                {inc.id}
                              </Link>
                              {isRemoved && <span className="text-[10px] uppercase font-mono px-1.5 py-0.5 rounded bg-gray-200 text-gray-700">Removed</span>}
                            </div>
                            <p className="text-content-muted truncate">{(inc.signal || inc.raw_signal || "").slice(0, 40)}…</p>
                          </div>
                        </div>
                        <div className="flex items-center gap-2 shrink-0">
                          <span className={`text-xs px-2 py-0.5 rounded-full ${statusColor(inc.status)}`}>
                            {inc.status.replace(/_/g, " ")}
                          </span>
                          {isRemoved ? (
                            <Button
                              variant="ghost"
                              size="icon"
                              className="h-7 w-7 text-content-muted hover:text-brand-green"
                              onClick={(e) => handleRestoreIncident(inc.id, e)}
                              title="Restore to feed"
                            >
                              <RotateCcw className="h-3.5 w-3.5" />
                            </Button>
                          ) : (
                            <Button
                              variant="ghost"
                              size="icon"
                              className="h-7 w-7 text-content-muted hover:text-red-500"
                              onClick={(e) => handleDismissIncident(inc.id, e)}
                              title="Remove from feed"
                            >
                              <Trash2 className="h-3.5 w-3.5" />
                            </Button>
                          )}
                        </div>
                      </li>
                    )
                  })}
                </ul>
              )}
            </CardContent>
          </Card>
        </div>

        <div className="space-y-6">
          <Card className="shadow-none border-border">
            <div className="p-6 pb-4 border-b border-border">
              <h3 className="font-semibold">Metrics Summary</h3>
            </div>
            <CardContent className="p-0">
              <ul className="divide-y divide-border text-small">
                <li className="p-4 px-6 flex items-center justify-between">
                  <span className="flex items-center gap-2 text-content-secondary">
                    <CheckCircle className="h-4 w-4 text-green-500" /> SLA Compliance
                  </span>
                  <span className="font-medium">
                    {loading ? "…"
                      : isInsufficient ? "Insufficient data"
                      : metrics?.sla_compliance_rate !== undefined
                        ? `${Math.round(metrics.sla_compliance_rate * 100)}%`
                        : "—"}
                  </span>
                </li>
                <li className="p-4 px-6 flex items-center justify-between">
                  <span className="flex items-center gap-2 text-content-secondary">
                    <RefreshCcw className="h-4 w-4 text-orange-500" /> Rework Rate
                  </span>
                  <span className="font-medium">
                    {loading ? "…"
                      : isInsufficient ? "Insufficient data"
                      : metrics?.rework_rate !== undefined
                        ? `${Math.round(metrics.rework_rate * 100)}%`
                        : "—"}
                  </span>
                </li>
                <li className="p-4 px-6 flex items-center justify-between">
                  <span className="flex items-center gap-2 text-content-secondary">
                    <CheckCircle className="h-4 w-4 text-brand-green" /> First-time Resolution
                  </span>
                  <span className="font-medium">
                    {loading ? "…"
                      : isInsufficient ? "Insufficient data"
                      : metrics?.first_time_resolution_rate !== undefined
                        ? `${Math.round(metrics.first_time_resolution_rate * 100)}%`
                        : "—"}
                  </span>
                </li>
              </ul>
              <div className="p-4 px-6">
                <Link href="/app/analytics" className="text-small text-brand-green-dark hover:underline">
                  View full analytics →
                </Link>
              </div>
            </CardContent>
          </Card>
        </div>
      </div>
    </div>
  )
}
