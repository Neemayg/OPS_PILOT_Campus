"use client"

import { useEffect, useState } from "react"
import { Card, CardContent } from "@/components/ui/card"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import {
  BarChart, Activity, Clock, ShieldAlert, CheckCircle,
  RefreshCcw, AlertTriangle, Briefcase, Loader2, RefreshCw,
} from "lucide-react"
import Link from "next/link"
import { MetricsApi, IncidentApi, BackendMetrics, BackendIncident, isApiError } from "@/domain/api/client"

// Format minutes to human readable
function fmtMinutes(mins?: number): string {
  if (mins === undefined || mins === null) return "—"
  if (mins < 60) return `${Math.round(mins)}m`
  return `${Math.floor(mins / 60)}h ${Math.round(mins % 60)}m`
}

// Format percentage — show "N/A" if undefined
function fmtPct(val?: number): string {
  if (val === undefined || val === null) return "N/A"
  return `${Math.round(val * 100)}%`
}

export default function AnalyticsPage() {
  const [metrics, setMetrics] = useState<BackendMetrics | null>(null)
  const [incidents, setIncidents] = useState<BackendIncident[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)

  const fetchData = async () => {
    setLoading(true)
    setError(null)
    try {
      const [metricsData, incidentData] = await Promise.all([
        MetricsApi.getOperations(),
        IncidentApi.list(),
      ])
      setMetrics(metricsData)
      setIncidents(incidentData.incidents || [])
    } catch (e) {
      setError(isApiError(e) ? e.message : "Could not load metrics from backend.")
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => { fetchData() }, [])

  if (loading) {
    return (
      <div className="flex items-center justify-center h-64">
        <Loader2 className="h-6 w-6 animate-spin text-content-muted mr-3" />
        <span className="text-content-secondary">Loading metrics from backend…</span>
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
              <p className="font-medium text-red-800">Metrics unavailable</p>
              <p className="text-small text-red-600 mt-1">{error}</p>
              <Button variant="outline" size="sm" className="mt-3" onClick={fetchData}>Retry</Button>
            </div>
          </div>
        </Card>
      </div>
    )
  }

  const isInsufficient = metrics?.availability === "insufficient_data"

  return (
    <div className="space-y-8 max-w-7xl mx-auto pb-20">

      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
        <div>
          <h1 className="text-h1 font-semibold">Analytics</h1>
          <p className="text-body text-content-secondary mt-1">
            Operational metrics — live from backend
          </p>
        </div>
        <div className="flex items-center gap-2">
          {isInsufficient && (
            <Badge className="bg-yellow-100 text-yellow-800">Insufficient data</Badge>
          )}
          <Button variant="outline" size="sm" onClick={fetchData}>
            <RefreshCw className="h-4 w-4 mr-2" /> Refresh
          </Button>
        </div>
      </div>

      {/* Insufficient Data Notice */}
      {isInsufficient && (
        <Card className="p-4 border-yellow-200 bg-yellow-50">
          <div className="flex items-start gap-3">
            <AlertTriangle className="h-5 w-5 text-yellow-600 shrink-0" />
            <p className="text-small text-yellow-800">
              The backend reports insufficient data for metric calculations.
              Run <code className="bg-yellow-100 px-1 rounded font-mono">opspilot demo</code> and complete
              some incidents to generate meaningful metrics.
            </p>
          </div>
        </Card>
      )}

      {/* KPI Grid */}
      <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
        <Card className="p-5 shadow-none border-border">
          <div className="flex items-center gap-2 mb-3">
            <Activity className="h-5 w-5 text-content-muted" />
            <p className="text-small font-medium text-content-secondary">Open Incidents</p>
          </div>
          <p className="text-h2 font-semibold">{metrics?.open_incidents ?? "—"}</p>
          <p className="text-caption text-content-muted mt-1">of {metrics?.total_incidents ?? "—"} total</p>
        </Card>

        <Card className="p-5 shadow-none border-border">
          <div className="flex items-center gap-2 mb-3">
            <CheckCircle className="h-5 w-5 text-green-600" />
            <p className="text-small font-medium text-content-secondary">Resolved</p>
          </div>
          <p className="text-h2 font-semibold text-green-700">{metrics?.resolved_incidents ?? "—"}</p>
        </Card>

        <Card className="p-5 shadow-none border-border">
          <div className="flex items-center gap-2 mb-3">
            <Clock className="h-5 w-5 text-content-muted" />
            <p className="text-small font-medium text-content-secondary">MTTA</p>
          </div>
          <p className="text-h2 font-semibold">
            {isInsufficient ? <span className="text-content-muted text-h3">Insufficient data</span> : fmtMinutes(metrics?.mtta_minutes)}
          </p>
          <p className="text-caption text-content-muted mt-1">Mean time to acknowledge</p>
        </Card>

        <Card className="p-5 shadow-none border-border">
          <div className="flex items-center gap-2 mb-3">
            <Clock className="h-5 w-5 text-content-muted" />
            <p className="text-small font-medium text-content-secondary">MTTR</p>
          </div>
          <p className="text-h2 font-semibold">
            {isInsufficient ? <span className="text-content-muted text-h3">Insufficient data</span> : fmtMinutes(metrics?.mttr_minutes)}
          </p>
          <p className="text-caption text-content-muted mt-1">Mean time to resolve</p>
        </Card>

        <Card className="p-5 shadow-none border-border">
          <div className="flex items-center gap-2 mb-3">
            <ShieldAlert className="h-5 w-5 text-content-muted" />
            <p className="text-small font-medium text-content-secondary">SLA Compliance</p>
          </div>
          <p className="text-h2 font-semibold">
            {isInsufficient ? <span className="text-content-muted text-h3">Insufficient data</span> : fmtPct(metrics?.sla_compliance_rate)}
          </p>
        </Card>

        <Card className="p-5 shadow-none border-border">
          <div className="flex items-center gap-2 mb-3">
            <CheckCircle className="h-5 w-5 text-brand-green" />
            <p className="text-small font-medium text-content-secondary">First-time Resolution</p>
          </div>
          <p className="text-h2 font-semibold">
            {isInsufficient ? <span className="text-content-muted text-h3">Insufficient data</span> : fmtPct(metrics?.first_time_resolution_rate)}
          </p>
        </Card>

        <Card className="p-5 shadow-none border-border">
          <div className="flex items-center gap-2 mb-3">
            <RefreshCcw className="h-5 w-5 text-orange-500" />
            <p className="text-small font-medium text-content-secondary">Rework Rate</p>
          </div>
          <p className="text-h2 font-semibold">
            {isInsufficient ? <span className="text-content-muted text-h3">Insufficient data</span> : fmtPct(metrics?.rework_rate)}
          </p>
        </Card>
      </div>

      {/* Recent Incidents Table */}
      <div>
        <div className="flex justify-between items-end mb-4">
          <h2 className="text-h2 font-semibold">Recent Incidents</h2>
          <Link href="/app/incidents" className="text-small text-content-secondary hover:text-content-primary">
            View all →
          </Link>
        </div>
        {incidents.length === 0 ? (
          <Card className="p-8 border-border text-center text-content-muted text-small">
            No incidents in backend. Run <code className="bg-surface px-1.5 py-0.5 rounded font-mono">opspilot demo</code> to seed data.
          </Card>
        ) : (
          <Card className="shadow-none border-border overflow-hidden">
            <div className="overflow-x-auto">
              <table className="w-full text-small">
                <thead className="border-b border-border bg-canvas">
                  <tr>
                    <th className="text-left p-4 font-medium text-content-secondary">ID</th>
                    <th className="text-left p-4 font-medium text-content-secondary">Signal</th>
                    <th className="text-left p-4 font-medium text-content-secondary">Status</th>
                    <th className="text-left p-4 font-medium text-content-secondary">Priority</th>
                    <th className="text-left p-4 font-medium text-content-secondary">Reporter</th>
                    <th className="text-left p-4 font-medium text-content-secondary">Created</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-border">
                  {incidents.slice(0, 15).map((inc) => (
                    <tr key={inc.id} className="hover:bg-surface/50 transition-colors">
                      <td className="p-4 font-mono text-content-secondary">
                        <Link href={`/app/incidents/${inc.id}`} className="hover:text-content-primary">
                          {inc.id}
                        </Link>
                      </td>
                      <td className="p-4 max-w-xs">
                        <span className="line-clamp-1">{inc.signal}</span>
                      </td>
                      <td className="p-4">
                        <span className="text-xs font-medium px-2 py-0.5 rounded-full bg-surface border border-border">
                          {inc.status.replace(/_/g, " ")}
                        </span>
                      </td>
                      <td className="p-4">{inc.priority || "—"}</td>
                      <td className="p-4 text-content-secondary">{inc.reporter_name}</td>
                      <td className="p-4 text-content-muted font-mono text-caption">
                        {new Date(inc.created_at).toLocaleDateString()}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </Card>
        )}
      </div>
    </div>
  )
}
