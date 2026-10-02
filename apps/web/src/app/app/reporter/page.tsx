"use client"

import { useEffect, useState } from "react"
import Link from "next/link"
import { Card, CardContent } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { PlusCircle, Clock, CheckCircle2, AlertCircle, FileText, Bell } from "lucide-react"
import { IncidentApi, BackendIncident, NotificationsApi, NotificationItem } from "@/domain/api/client"

import { RoleGuard } from "@/components/layout/RoleGuard"

export default function ReporterDashboard() {
  const [incidents, setIncidents] = useState<BackendIncident[]>([])
  const [notifications, setNotifications] = useState<NotificationItem[]>([])
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    async function loadData() {
      try {
        const [incRes, notifRes] = await Promise.all([
          IncidentApi.listIncidents(),
          NotificationsApi.list().catch(() => [])
        ])
        setIncidents(incRes || [])
        setNotifications(notifRes || [])
      } catch (e) {
        console.error("Failed to load reporter data", e)
      } finally {
        setLoading(false)
      }
    }
    loadData()
  }, [])

  const openIncidents = incidents.filter(i => i.status === "reported" || i.status === "OPEN" || i.status === "NEW")
  const inProgressIncidents = incidents.filter(i => i.status === "in_progress" || i.status === "IN_PROGRESS")
  const resolvedIncidents = incidents.filter(i => i.status === "resolved" || i.status === "RESOLVED" || i.status === "closed" || i.status === "CLOSED")

  return (
    <RoleGuard allowedRoles={["REPORTER"]}>
      <div className="min-h-screen bg-slate-950 text-slate-100 p-6">
      <div className="max-w-6xl mx-auto space-y-6">
        {/* Header */}
        <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4 border-b border-slate-800 pb-5">
          <div>
            <div className="flex items-center gap-2 mb-1">
              <Badge className="bg-blue-600 text-white font-mono text-[10px]">REPORTER PORTAL</Badge>
              <span className="text-xs text-slate-400 font-mono">Academic & Staff Intake</span>
            </div>
            <h1 className="text-2xl font-bold tracking-tight text-white">My Issue Reports</h1>
            <p className="text-slate-400 text-sm">Submit problems, track real-time resolution status, and confirm fixes.</p>
          </div>
          <Link href="/app/reporter/report">
            <Button className="bg-indigo-600 hover:bg-indigo-500 text-white flex items-center gap-2 font-medium px-4 py-2 rounded-lg">
              <PlusCircle className="h-4 w-4" />
              Report an Issue
            </Button>
          </Link>
        </div>

        {/* Status Metrics Cards */}
        <div className="grid grid-cols-1 sm:grid-cols-3 gap-4">
          <Card className="bg-slate-900 border-slate-800 p-4">
            <CardContent className="p-0 flex items-center justify-between">
              <div>
                <p className="text-xs text-slate-400 font-mono">UNDER REVIEW</p>
                <p className="text-2xl font-bold text-blue-400">{openIncidents.length}</p>
              </div>
              <AlertCircle className="h-8 w-8 text-blue-500/30" />
            </CardContent>
          </Card>
          <Card className="bg-slate-900 border-slate-800 p-4">
            <CardContent className="p-0 flex items-center justify-between">
              <div>
                <p className="text-xs text-slate-400 font-mono">TECHNICIAN WORKING</p>
                <p className="text-2xl font-bold text-amber-400">{inProgressIncidents.length}</p>
              </div>
              <Clock className="h-8 w-8 text-amber-500/30" />
            </CardContent>
          </Card>
          <Card className="bg-slate-900 border-slate-800 p-4">
            <CardContent className="p-0 flex items-center justify-between">
              <div>
                <p className="text-xs text-slate-400 font-mono">RESOLVED / VERIFIED</p>
                <p className="text-2xl font-bold text-emerald-400">{resolvedIncidents.length}</p>
              </div>
              <CheckCircle2 className="h-8 w-8 text-emerald-500/30" />
            </CardContent>
          </Card>
        </div>

        {/* Notifications Alert Banner */}
        {notifications.length > 0 && (
          <Card className="bg-indigo-950/30 border border-indigo-800/40 p-4">
            <div className="flex items-start gap-3">
              <Bell className="h-5 w-5 text-indigo-400 mt-0.5" />
              <div className="flex-1">
                <h4 className="text-xs font-mono text-indigo-300">RECENT NOTIFICATION</h4>
                <p className="text-sm font-medium text-slate-200 mt-0.5">{notifications[0].title}</p>
                <p className="text-xs text-slate-400 mt-1">{notifications[0].message}</p>
              </div>
            </div>
          </Card>
        )}

        {/* Incident List */}
        <div className="space-y-4">
          <h2 className="text-lg font-semibold text-white">Submitted Incidents</h2>
          {loading ? (
            <div className="text-slate-500 text-sm py-8 text-center">Loading submitted reports...</div>
          ) : incidents.length === 0 ? (
            <Card className="bg-slate-900 border-slate-800 p-8 text-center">
              <FileText className="h-10 w-10 text-slate-600 mx-auto mb-3" />
              <p className="text-slate-300 font-medium text-sm">No issues reported yet</p>
              <p className="text-xs text-slate-500 mt-1">Report a facility problem, leak, or electrical fault to get started.</p>
            </Card>
          ) : (
            incidents.map((inc) => (
              <Card key={inc.id} className="bg-slate-900 border-slate-800 p-5">
                <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
                  <div className="space-y-2">
                    <div className="flex items-center gap-2">
                      <Badge className="bg-slate-800 text-slate-300 border-slate-700 font-mono text-xs">
                        {inc.id.startsWith("OP-") ? inc.id : `OPS-2026-${inc.id}`}
                      </Badge>
                      <Badge className="bg-indigo-950 text-indigo-400 border-indigo-800/40 text-[10px]">
                        {inc.location_id || "Main Campus"}
                      </Badge>
                    </div>
                    <h3 className="font-medium text-white text-sm">{inc.raw_signal || inc.signal}</h3>
                    <p className="text-xs text-slate-500 font-mono">Reported on {new Date(inc.created_at).toLocaleString()}</p>
                  </div>

                  {/* Public Status Timeline for Reporter */}
                  <div className="flex items-center gap-2 text-xs font-mono bg-slate-950 px-3 py-2 rounded-lg border border-slate-800">
                    <span className={inc.status === "reported" ? "text-indigo-400 font-bold" : "text-slate-500"}>Received</span>
                    <span className="text-slate-700">→</span>
                    <span className={inc.status === "in_progress" ? "text-amber-400 font-bold" : "text-slate-500"}>Assigned</span>
                    <span className="text-slate-700">→</span>
                    <span className={inc.status === "resolved" || inc.status === "CLOSED" ? "text-emerald-400 font-bold" : "text-slate-500"}>Resolved</span>
                  </div>
                </div>
              </Card>
            ))
          )}
        </div>
      </div>
    </div>
    </RoleGuard>
  )
}
