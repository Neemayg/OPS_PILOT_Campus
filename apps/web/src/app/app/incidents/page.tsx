"use client"

import { useEffect, useState } from "react"
import Link from "next/link"
import { AlertTriangle, Clock, Plus, Loader2, RefreshCw, Trash2, RotateCcw, Eye, EyeOff } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent } from "@/components/ui/card"
import { IncidentApi, BackendIncident, isApiError } from "@/domain/api/client"

// Map backend status to display color
function statusVariant(status: string): string {
  switch (status) {
    case "NEW": return "bg-blue-100 text-blue-800"
    case "UNDERSTANDING": return "bg-purple-100 text-purple-800"
    case "CONTEXTUALIZED": return "bg-indigo-100 text-indigo-800"
    case "DECISION_PENDING": return "bg-yellow-100 text-yellow-800"
    case "AWAITING_APPROVAL": return "bg-orange-100 text-orange-800"
    case "ASSIGNED": return "bg-cyan-100 text-cyan-800"
    case "IN_PROGRESS": return "bg-brand-green-soft text-brand-green-dark"
    case "AWAITING_VERIFICATION": return "bg-yellow-100 text-yellow-800"
    case "RESOLVED": return "bg-green-100 text-green-800"
    case "CLOSED": return "bg-gray-100 text-gray-600"
    default: return "bg-gray-100 text-gray-600"
  }
}

function priorityVariant(priority?: string): string {
  switch (priority) {
    case "P1": return "bg-red-100 text-red-800"
    case "P2": return "bg-orange-100 text-orange-800"
    case "P3": return "bg-yellow-100 text-yellow-800"
    default: return "bg-gray-100 text-gray-600"
  }
}

function timeAgo(isoDate: string): string {
  const diff = Date.now() - new Date(isoDate).getTime()
  const mins = Math.floor(diff / 60000)
  if (mins < 1) return "just now"
  if (mins < 60) return `${mins}m ago`
  const hrs = Math.floor(mins / 60)
  if (hrs < 24) return `${hrs}h ago`
  return `${Math.floor(hrs / 24)}d ago`
}

export default function IncidentsPage() {
  const [incidents, setIncidents] = useState<BackendIncident[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [dismissedIds, setDismissedIds] = useState<string[]>([])
  const [showDismissed, setShowDismissed] = useState(false)

  useEffect(() => {
    try {
      const saved = localStorage.getItem("opspilot_dismissed_incidents")
      if (saved) setDismissedIds(JSON.parse(saved))
    } catch { /* storage fallback */ }
  }, [])

  const handleDismiss = (id: string, e: React.MouseEvent) => {
    e.preventDefault()
    e.stopPropagation()
    const updated = [...dismissedIds, id]
    setDismissedIds(updated)
    try { localStorage.setItem("opspilot_dismissed_incidents", JSON.stringify(updated)) } catch {}
  }

  const handleRestore = (id: string, e: React.MouseEvent) => {
    e.preventDefault()
    e.stopPropagation()
    const updated = dismissedIds.filter(i => i !== id)
    setDismissedIds(updated)
    try { localStorage.setItem("opspilot_dismissed_incidents", JSON.stringify(updated)) } catch {}
  }

  const fetchIncidents = async () => {
    setLoading(true)
    setError(null)
    try {
      const data = await IncidentApi.list()
      setIncidents(data.incidents || [])
    } catch (e) {
      if (isApiError(e)) {
        setError(`Backend error ${e.status}: ${e.message}`)
      } else {
        setError("Could not reach the OpsPilot backend. Is it running?")
      }
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => { fetchIncidents() }, [])

  const visibleIncidents = incidents.filter(i => showDismissed || !dismissedIds.includes(i.id))

  return (
    <div className="space-y-6 max-w-7xl mx-auto">
      <header className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
        <div>
          <h1 className="text-h1 font-semibold">Incident Queue</h1>
          <p className="text-body text-content-secondary mt-1">
            Active operational incidents — live from backend
          </p>
        </div>
        <div className="flex items-center gap-3">
          {dismissedIds.length > 0 && (
            <Button
              variant="outline"
              size="sm"
              onClick={() => setShowDismissed(!showDismissed)}
              className="text-xs text-content-muted"
            >
              {showDismissed ? <EyeOff className="h-3.5 w-3.5 mr-1.5" /> : <Eye className="h-3.5 w-3.5 mr-1.5" />}
              {showDismissed ? "Hide Removed" : `${dismissedIds.length} Removed`}
            </Button>
          )}
          <Button variant="outline" size="sm" onClick={fetchIncidents} disabled={loading}>
            <RefreshCw className={`h-4 w-4 mr-2 ${loading ? "animate-spin" : ""}`} />
            Refresh
          </Button>
          <Button asChild>
            <Link href="/app/incidents/report">
              <Plus className="h-4 w-4 mr-2" /> Report Incident
            </Link>
          </Button>
        </div>
      </header>

      {/* Loading */}
      {loading && (
        <Card className="p-12 border-border flex items-center justify-center">
          <Loader2 className="h-6 w-6 animate-spin text-content-muted mr-3" />
          <span className="text-content-secondary">Loading incidents from backend…</span>
        </Card>
      )}

      {/* Error */}
      {!loading && error && (
        <Card className="p-6 border-red-200 bg-red-50">
          <div className="flex items-start gap-3">
            <AlertTriangle className="h-5 w-5 text-red-500 shrink-0 mt-0.5" />
            <div>
              <p className="font-medium text-red-800">Backend unavailable</p>
              <p className="text-small text-red-600 mt-1">{error}</p>
              <Button variant="outline" size="sm" className="mt-3" onClick={fetchIncidents}>
                Retry
              </Button>
            </div>
          </div>
        </Card>
      )}

      {/* Empty */}
      {!loading && !error && visibleIncidents.length === 0 && (
        <Card className="p-12 border-border flex flex-col items-center gap-4 text-center">
          <p className="text-content-secondary">
            {dismissedIds.length > 0 && !showDismissed
              ? "All queue incidents are currently removed from view."
              : "No incidents found in the backend."}
          </p>
          <p className="text-small text-content-muted">
            Run <code className="bg-surface px-1.5 py-0.5 rounded font-mono">opspilot demo</code> to seed demo data,
            or report a new incident.
          </p>
          <Button asChild>
            <Link href="/app/incidents/report">Report Incident</Link>
          </Button>
        </Card>
      )}

      {/* Incident list */}
      {!loading && !error && visibleIncidents.length > 0 && (
        <div className="space-y-3">
          {visibleIncidents.map((inc) => {
            const isRemoved = dismissedIds.includes(inc.id)
            return (
              <Card
                key={inc.id}
                className={`p-5 border-border hover:border-brand-green/30 transition-colors ${isRemoved ? "opacity-60 bg-surface/30" : ""}`}
              >
                <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
                  <div className="flex items-start gap-4">
                    <div className="bg-warning-surface text-warning p-2 rounded-lg shrink-0">
                      <AlertTriangle className="h-4 w-4" />
                    </div>
                    <div>
                      <div className="flex flex-wrap items-center gap-2 mb-1">
                        <span className="font-mono text-small text-content-secondary">{inc.id}</span>
                        {isRemoved && (
                          <span className="text-[10px] font-mono uppercase px-1.5 py-0.5 rounded bg-gray-200 text-gray-700">
                            Removed
                          </span>
                        )}
                        <span className={`text-xs font-medium px-2 py-0.5 rounded-full ${statusVariant(inc.status)}`}>
                          {inc.status.replace(/_/g, " ")}
                        </span>
                        {inc.priority && (
                          <span className={`text-xs font-medium px-2 py-0.5 rounded-full ${priorityVariant(inc.priority)}`}>
                            {inc.priority}
                          </span>
                        )}
                      </div>
                      <p className="text-body font-medium line-clamp-1">{inc.signal}</p>
                      <div className="flex items-center gap-3 mt-1 text-small text-content-secondary">
                        <span>Reporter: {inc.reporter_name}</span>
                        <span className="flex items-center gap-1">
                          <Clock className="h-3.5 w-3.5" />
                          {timeAgo(inc.created_at)}
                        </span>
                      </div>
                    </div>
                  </div>
                  <div className="flex items-center gap-2 shrink-0">
                    {isRemoved ? (
                      <Button
                        variant="outline"
                        size="sm"
                        onClick={(e) => handleRestore(inc.id, e)}
                        className="text-xs text-content-muted hover:text-brand-green"
                        title="Restore incident to feed"
                      >
                        <RotateCcw className="h-3.5 w-3.5 mr-1" /> Restore
                      </Button>
                    ) : (
                      <Button
                        variant="ghost"
                        size="sm"
                        onClick={(e) => handleDismiss(inc.id, e)}
                        className="text-xs text-content-muted hover:text-red-500"
                        title="Remove incident from feed"
                      >
                        <Trash2 className="h-3.5 w-3.5 mr-1" /> Remove
                      </Button>
                    )}
                    <Button variant="outline" size="sm" asChild>
                      <Link href={`/app/incidents/${inc.id}`}>Open →</Link>
                    </Button>
                  </div>
                </div>
              </Card>
            )
          })}
        </div>
      )}
    </div>
  )
}
