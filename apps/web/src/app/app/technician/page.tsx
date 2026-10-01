"use client"

import { useEffect, useState } from "react"
import Link from "next/link"
import { ArrowRight, MapPin, Clock, CheckCircle2, AlertTriangle, Loader2, RefreshCw } from "lucide-react"
import { Badge } from "@/components/ui/badge"
import { Card } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { TaskApi, BackendTask, isApiError } from "@/domain/api/client"

function statusLabel(s: string) { return s.replace(/_/g, " ") }

function statusColor(status: string): string {
  switch (status.toUpperCase()) {
    case "PENDING": case "PENDING_APPROVAL": return "bg-gray-100 text-gray-700"
    case "ASSIGNED": return "bg-blue-100 text-blue-800"
    case "ACCEPTED": case "IN_PROGRESS": return "bg-yellow-100 text-yellow-800"
    case "COMPLETED": case "VERIFIED": return "bg-green-100 text-green-800"
    default: return "bg-gray-100 text-gray-600"
  }
}

export default function TechnicianHome() {
  const [tasks, setTasks]     = useState<BackendTask[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError]     = useState<string | null>(null)

  // Canonical demo technician
  const techId = "tech-hvac-01"
  const techName = "Dave Miller"

  const fetchMyTasks = async () => {
    setLoading(true); setError(null)
    try {
      // Query tasks assigned to canonical technician from backend API
      const data = await TaskApi.list({ assigned_to: techId })
      const fetched = Array.isArray(data) ? data : (data as { tasks: BackendTask[] }).tasks || []
      setTasks(fetched)
      
      // Cache tasks locally for offline use
      import("@/lib/offlineSync").then(m => m.cacheTasks(fetched)).catch(() => {})
    } catch (e) {
      // Fallback to offline cached tasks if network is unavailable
      const { getCachedTasks } = await import("@/lib/offlineSync")
      const cached = getCachedTasks()
      if (cached.length > 0) {
        setTasks(cached)
        setError(null)
      } else {
        setError(isApiError(e) ? e.message : "Could not load technician tasks from backend.")
      }
    } finally { setLoading(false) }
  }

  useEffect(() => { fetchMyTasks() }, [])

  return (
    <div className="max-w-3xl mx-auto space-y-6 pb-20 p-4 sm:p-0">
      
      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
        <div>
          <h1 className="text-h2 font-semibold text-content-primary">My Work Queue</h1>
          <p className="text-small text-content-secondary mt-1">
            Logged in as <span className="font-medium text-content-primary">{techName}</span> ({techId})
          </p>
        </div>
        <Button variant="outline" size="sm" onClick={fetchMyTasks} disabled={loading}>
          <RefreshCw className={`h-4 w-4 mr-2 ${loading ? "animate-spin" : ""}`} /> Refresh
        </Button>
      </div>

      {loading && (
        <Card className="p-12 flex items-center justify-center">
          <Loader2 className="h-6 w-6 animate-spin text-content-muted mr-3" />
          <span className="text-content-secondary text-small">Loading technician work queue…</span>
        </Card>
      )}

      {!loading && error && (
        <Card className="p-6 border-red-200 bg-red-50">
          <div className="flex items-start gap-3">
            <AlertTriangle className="h-5 w-5 text-red-500 shrink-0" />
            <div>
              <p className="font-medium text-red-800 text-small">Technician API error</p>
              <p className="text-small text-red-600 mt-1">{error}</p>
              <Button variant="outline" size="sm" className="mt-3" onClick={fetchMyTasks}>Retry</Button>
            </div>
          </div>
        </Card>
      )}

      {!loading && !error && (
        <div className="space-y-4">
          {tasks.length === 0 ? (
            <Card className="p-8 border-border text-center space-y-2">
              <p className="text-body font-medium text-content-primary">No tasks assigned to you right now.</p>
              <p className="text-small text-content-secondary">
                Run <code className="bg-surface px-1.5 py-0.5 rounded font-mono">opspilot demo</code> to populate work items.
              </p>
            </Card>
          ) : (
            tasks.map((task) => {
              const isUrgent = ["ASSIGNED", "ACCEPTED", "IN_PROGRESS"].includes(task.status.toUpperCase())

              return (
                <Card key={task.id} className="p-5 border-border shadow-sm flex flex-col gap-4 hover:border-brand-green/30 transition-colors">
                  <div className="flex justify-between items-start">
                    <div>
                      <div className="flex items-center gap-2 mb-2">
                        <span className="font-mono text-small font-medium text-content-secondary">{task.id}</span>
                        <Badge variant="outline" className={`border-none ${statusColor(task.status)}`}>
                          {statusLabel(task.status)}
                        </Badge>
                      </div>
                      <h3 className="text-body font-semibold">{task.title}</h3>
                      {task.description && (
                        <p className="text-small text-content-secondary mt-1 line-clamp-2">{task.description}</p>
                      )}
                    </div>
                  </div>

                  <div className="flex flex-wrap items-center gap-4 text-small text-content-secondary pt-2 border-t border-border">
                    <span className="flex items-center gap-1.5">
                      <MapPin className="h-4 w-4 shrink-0 text-content-muted" /> Incident: <Link href={`/app/incidents/${task.incident_id}`} className="underline font-mono ml-1">{task.incident_id}</Link>
                    </span>
                    {isUrgent && (
                      <span className="flex items-center gap-1.5 text-warning font-medium">
                        <Clock className="h-4 w-4 shrink-0" /> In Progress
                      </span>
                    )}
                  </div>

                  <div className="flex justify-end">
                    <Button asChild className="w-full sm:w-auto">
                      <Link href={`/app/tasks/${task.id}`}>
                        Open Task <ArrowRight className="ml-2 h-4 w-4" />
                      </Link>
                    </Button>
                  </div>
                </Card>
              )
            })
          )}
        </div>
      )}

    </div>
  )
}
