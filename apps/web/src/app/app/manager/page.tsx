"use client"

import { useEffect, useState } from "react"
import { Card, CardContent } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { AlertCircle, CheckCircle2, Clock, Users, ShieldAlert, ChevronRight, UserCheck, Bot } from "lucide-react"
import { IncidentApi, TaskApi, BackendIncident, BackendTask } from "@/domain/api/client"
import { RoleGuard } from "@/components/layout/RoleGuard"

export default function ManagerTriageDashboard() {
  return (
    <RoleGuard allowedRoles={["TRIAGE_MANAGER", "MANAGER", "DEPARTMENT_MANAGER", "ADMIN"]}>
      <ManagerTriageDashboardContent />
    </RoleGuard>
  )
}

function ManagerTriageDashboardContent() {
  const [incidents, setIncidents] = useState<BackendIncident[]>([])
  const [tasks, setTasks] = useState<BackendTask[]>([])
  const [selectedIncident, setSelectedIncident] = useState<BackendIncident | null>(null)
  const [assignee, setAssignee] = useState("technician-dave")
  const [priority, setPriority] = useState("HIGH")
  const [loading, setLoading] = useState(true)
  const [actionMsg, setActionMsg] = useState<string | null>(null)

  useEffect(() => {
    async function loadData() {
      try {
        const [incRes, taskRes] = await Promise.all([
          IncidentApi.listIncidents(),
          TaskApi.listTasks().catch(() => [])
        ])
        setIncidents(incRes || [])
        setTasks(taskRes || [])
        if (incRes && incRes.length > 0) {
          setSelectedIncident(incRes[0])
        }
      } catch (e) {
        console.error("Failed to load manager queue", e)
      } finally {
        setLoading(false)
      }
    }
    loadData()
  }, [])

  const handleTriageAndAssign = async () => {
    if (!selectedIncident) return
    setActionMsg(null)
    try {
      // 1. Understand / Triage
      await IncidentApi.understandIncident(selectedIncident.id)
      await IncidentApi.buildContext(selectedIncident.id)
      await IncidentApi.evaluateDecision(selectedIncident.id)
      await IncidentApi.evaluatePolicy(selectedIncident.id)

      // 2. Create & Assign Task
      const taskRes = await TaskApi.createTask(selectedIncident.id, {
        title: `Work Package for ${selectedIncident.id}`,
        description: `Operational dispatch for ${selectedIncident.raw_signal || selectedIncident.signal}`,
      })

      await TaskApi.approveTask(taskRes.id)
      await TaskApi.assignTask(taskRes.id, assignee)

      setActionMsg(`Successfully triaged and assigned task ${taskRes.id} to Technician ${assignee}.`)
      
      // Refresh list
      const refreshedInc = await IncidentApi.listIncidents()
      setIncidents(refreshedInc)
    } catch (e: any) {
      setActionMsg(`Triage Error: ${e.message || "Failed to process task assignment"}`)
    }
  }

  return (
    <div className="min-h-screen bg-slate-950 text-slate-100 p-6">
      <div className="max-w-7xl mx-auto space-y-6">
        {/* Header */}
        <div className="flex flex-col md:flex-row md:items-center justify-between gap-4 border-b border-slate-800 pb-5">
          <div>
            <div className="flex items-center gap-2 mb-1">
              <Badge className="bg-amber-600 text-white font-mono text-[10px]">TRIAGE & OPERATIONS MANAGER</Badge>
              <span className="text-xs text-slate-400 font-mono">Department Workload Control</span>
            </div>
            <h1 className="text-2xl font-bold text-white">Operational Triage Queue</h1>
            <p className="text-slate-400 text-sm">Validate reports, review AI-assisted categorizations, confirm priority, and assign field teams.</p>
          </div>
          <div className="flex items-center gap-3">
            <Badge className="bg-slate-900 border border-slate-800 text-slate-300 font-mono px-3 py-1.5 text-xs">
              <Users className="h-3.5 w-3.5 text-amber-400 inline mr-1.5" />
              Active Techs: 4
            </Badge>
            <Badge className="bg-slate-900 border border-slate-800 text-slate-300 font-mono px-3 py-1.5 text-xs">
              <Clock className="h-3.5 w-3.5 text-red-400 inline mr-1.5" />
              SLA Risk: 1
            </Badge>
          </div>
        </div>

        {actionMsg && (
          <div className="p-4 bg-indigo-950/40 border border-indigo-500/30 rounded-lg text-indigo-300 text-sm">
            {actionMsg}
          </div>
        )}

        <div className="grid grid-cols-1 lg:grid-cols-12 gap-6">
          {/* Incoming Queue List */}
          <div className="lg:col-span-5 space-y-3">
            <h3 className="text-xs font-mono text-slate-400 uppercase">Incoming Reports ({incidents.length})</h3>
            {loading ? (
              <div className="text-slate-500 text-sm py-8 text-center">Loading triage queue...</div>
            ) : incidents.length === 0 ? (
              <Card className="bg-slate-900 border-slate-800 p-6 text-center text-slate-400 text-sm">No incoming incidents in queue.</Card>
            ) : (
              incidents.map((inc) => {
                const isSelected = selectedIncident?.id === inc.id
                return (
                  <Card
                    key={inc.id}
                    onClick={() => setSelectedIncident(inc)}
                    className={`cursor-pointer transition-all duration-150 bg-slate-900 border ${
                      isSelected ? "border-amber-500 bg-amber-950/20 ring-1 ring-amber-500" : "border-slate-800 hover:border-slate-700"
                    }`}
                  >
                    <CardContent className="p-4 space-y-2">
                      <div className="flex items-center justify-between">
                        <span className="font-mono text-xs text-indigo-400 font-bold">{inc.id}</span>
                        <Badge className="bg-slate-800 text-slate-300 text-[10px]">{inc.status}</Badge>
                      </div>
                      <p className="text-sm font-medium text-white line-clamp-2">{inc.raw_signal || inc.signal}</p>
                      <div className="flex items-center justify-between text-[11px] text-slate-500 font-mono pt-1 border-t border-slate-800/50">
                        <span>Loc: {inc.location_id || "Main Campus"}</span>
                        <span>{new Date(inc.created_at).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}</span>
                      </div>
                    </CardContent>
                  </Card>
                )
              })
            )}
          </div>

          {/* Triage Detail & AI Suggestion Panel */}
          <div className="lg:col-span-7">
            {selectedIncident ? (
              <Card className="bg-slate-900 border-slate-800 p-6 space-y-6">
                <div className="flex items-center justify-between border-b border-slate-800 pb-4">
                  <div>
                    <span className="font-mono text-xs text-amber-400">INCIDENT REVIEW</span>
                    <h2 className="text-xl font-bold text-white">{selectedIncident.id}</h2>
                  </div>
                  <Badge className="bg-red-500/10 border border-red-500/30 text-red-400 text-xs font-mono">HIGH PRIORITY CONFIRMED</Badge>
                </div>

                {/* Problem Signal */}
                <div>
                  <h4 className="text-xs font-mono text-slate-400 mb-1">REPORTED PROBLEM SIGNAL</h4>
                  <p className="text-sm bg-slate-950 p-3 rounded-lg border border-slate-800 text-slate-200">{selectedIncident.raw_signal || selectedIncident.signal}</p>
                </div>

                {/* Explicitly Labeled AI Suggestion Box */}
                <div className="bg-indigo-950/20 border border-indigo-500/30 rounded-lg p-4 space-y-3">
                  <div className="flex items-center justify-between">
                    <div className="flex items-center gap-2">
                      <Bot className="h-4 w-4 text-indigo-400" />
                      <span className="text-xs font-mono font-bold text-indigo-300">AI-ASSISTED SUGGESTION</span>
                    </div>
                    <Badge className="bg-indigo-500/20 text-indigo-300 text-[10px] font-mono">NON-AUTHORITATIVE</Badge>
                  </div>
                  <div className="grid grid-cols-2 gap-3 text-xs font-mono">
                    <div>
                      <span className="text-slate-400 block">Suggested Category:</span>
                      <span className="text-white font-bold">HVAC / Moisture Leak</span>
                    </div>
                    <div>
                      <span className="text-slate-400 block">Suggested Team:</span>
                      <span className="text-white font-bold">HVAC Team</span>
                    </div>
                    <div>
                      <span className="text-slate-400 block">Recommended Skill:</span>
                      <span className="text-white font-bold">Drain Flushing & Electrical Safety</span>
                    </div>
                    <div>
                      <span className="text-slate-400 block">Estimated SLA:</span>
                      <span className="text-amber-400 font-bold">90 Minutes</span>
                    </div>
                  </div>
                </div>

                {/* Manager Decision Override & Assignment */}
                <div className="space-y-4 pt-2">
                  <h4 className="text-xs font-mono text-slate-300">CONFIRM & ASSIGN DISPATCH</h4>
                  <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
                    <div>
                      <label className="block text-xs font-mono text-slate-400 mb-1">CONFIRMED PRIORITY</label>
                      <select
                        value={priority}
                        onChange={(e) => setPriority(e.target.value)}
                        className="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-sm text-slate-100"
                      >
                        <option value="CRITICAL">P1 - Critical Safety / Hazard</option>
                        <option value="HIGH">P2 - High Operational Risk</option>
                        <option value="MEDIUM">P3 - Routine Service Request</option>
                      </select>
                    </div>

                    <div>
                      <label className="block text-xs font-mono text-slate-400 mb-1">ASSIGN TECHNICIAN</label>
                      <select
                        value={assignee}
                        onChange={(e) => setAssignee(e.target.value)}
                        className="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-sm text-slate-100"
                      >
                        <option value="technician-dave">Dave Miller (HVAC Specialist)</option>
                        <option value="tech-elec-01">Sarah Jenkins (Electrical Lead)</option>
                        <option value="tech-plumb-01">Carlos Ruiz (Plumbing Specialist)</option>
                      </select>
                    </div>
                  </div>

                  <div className="flex gap-3 pt-3">
                    <Button
                      onClick={handleTriageAndAssign}
                      className="flex-1 bg-amber-600 hover:bg-amber-500 text-white font-medium py-2 rounded-lg text-sm"
                    >
                      Confirm Priority & Assign Technician
                    </Button>
                    <Button
                      variant="outline"
                      className="border-slate-800 text-slate-300 hover:bg-slate-800 text-sm"
                    >
                      Request Info
                    </Button>
                  </div>
                </div>
              </Card>
            ) : (
              <Card className="bg-slate-900 border-slate-800 p-8 text-center text-slate-500">Select an incident to triage.</Card>
            )}
          </div>
        </div>
      </div>
    </div>
  )
}
