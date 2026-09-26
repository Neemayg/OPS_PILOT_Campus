"use client"

import { useEffect, useState } from "react"
import Link from "next/link"
import { AlertTriangle, Clock, Loader2, RefreshCw, Check, ArrowRight } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { TaskApi, BackendTask, isApiError } from "@/domain/api/client"

function statusLabel(s: string) { return s.replace(/_/g, " ") }

function statusColor(status: string): string {
  switch (status) {
    case "PENDING":     return "bg-gray-100 text-gray-700"
    case "ASSIGNED":    return "bg-blue-100 text-blue-800"
    case "ACCEPTED":    return "bg-indigo-100 text-indigo-800"
    case "IN_PROGRESS": return "bg-yellow-100 text-yellow-800"
    case "COMPLETED":   return "bg-green-100 text-green-800"
    default:            return "bg-gray-100 text-gray-600"
  }
}

function timeAgo(iso: string) {
  const diff = Date.now() - new Date(iso).getTime()
  const mins = Math.floor(diff / 60000)
  if (mins < 1) return "just now"
  if (mins < 60) return `${mins}m ago`
  return `${Math.floor(mins / 60)}h ago`
}

export default function TasksPage() {
  const [tasks, setTasks]     = useState<BackendTask[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError]     = useState<string | null>(null)

  const fetchTasks = async () => {
    setLoading(true); setError(null)
    try {
      const data = await TaskApi.list()
      setTasks(Array.isArray(data) ? data : (data as { tasks: BackendTask[] }).tasks || [])
    } catch (e) {
      setError(isApiError(e) ? e.message : "Could not load tasks from backend.")
    } finally { setLoading(false) }
  }

  useEffect(() => { fetchTasks() }, [])

  return (
    <div className="space-y-6 max-w-5xl mx-auto">
      <header className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
        <div>
          <h1 className="text-h1 font-semibold">Tasks</h1>
          <p className="text-body text-content-secondary mt-1">Active operational tasks — live from backend</p>
        </div>
        <Button variant="outline" size="sm" onClick={fetchTasks} disabled={loading}>
          <RefreshCw className={`h-4 w-4 mr-2 ${loading ? "animate-spin" : ""}`} /> Refresh
        </Button>
      </header>

      {loading && (
        <Card className="p-12 flex items-center justify-center">
          <Loader2 className="h-6 w-6 animate-spin text-content-muted mr-3" />
          <span className="text-content-secondary">Loading tasks…</span>
        </Card>
      )}

      {!loading && error && (
        <Card className="p-6 border-red-200 bg-red-50">
          <div className="flex items-start gap-3">
            <AlertTriangle className="h-5 w-5 text-red-500 shrink-0" />
            <div>
              <p className="font-medium text-red-800">Backend unavailable</p>
              <p className="text-small text-red-600 mt-1">{error}</p>
              <Button variant="outline" size="sm" className="mt-3" onClick={fetchTasks}>Retry</Button>
            </div>
          </div>
        </Card>
      )}

      {!loading && !error && tasks.length === 0 && (
        <Card className="p-12 flex flex-col items-center gap-3 text-center">
          <p className="text-content-secondary">No tasks found.</p>
          <p className="text-small text-content-muted">
            Run <code className="bg-surface px-1.5 py-0.5 rounded font-mono">opspilot demo</code> to seed demo data.
          </p>
        </Card>
      )}

      {!loading && !error && tasks.length > 0 && (
        <div className="space-y-3">
          {tasks.map((task) => (
            <Card key={task.id} className="p-5 border-border hover:border-brand-green/30 transition-colors">
              <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
                <div className="flex items-start gap-4">
                  <div className={`p-2 rounded-lg shrink-0 ${task.status === "COMPLETED" ? "bg-green-100" : "bg-warning-surface"}`}>
                    {task.status === "COMPLETED"
                      ? <Check className="h-4 w-4 text-green-600" />
                      : <AlertTriangle className="h-4 w-4 text-warning" />}
                  </div>
                  <div>
                    <div className="flex flex-wrap items-center gap-2 mb-1">
                      <span className="font-mono text-small text-content-secondary">{task.id}</span>
                      <span className={`text-xs font-medium px-2 py-0.5 rounded-full ${statusColor(task.status)}`}>
                        {statusLabel(task.status)}
                      </span>
                    </div>
                    <p className="font-medium">{task.title}</p>
                    <div className="flex items-center gap-3 mt-1 text-small text-content-secondary">
                      <span>Incident: <Link href={`/app/incidents/${task.incident_id}`} className="underline">{task.incident_id}</Link></span>
                      {task.assigned_to && <span>→ {task.assigned_to}</span>}
                      <span className="flex items-center gap-1">
                        <Clock className="h-3.5 w-3.5" /> {timeAgo(task.updated_at)}
                      </span>
                    </div>
                  </div>
                </div>
                <Button variant="outline" size="sm" asChild className="shrink-0">
                  <Link href={`/app/tasks/${task.id}`}>Open <ArrowRight className="h-3.5 w-3.5 ml-1" /></Link>
                </Button>
              </div>
            </Card>
          ))}
        </div>
      )}
    </div>
  )
}
