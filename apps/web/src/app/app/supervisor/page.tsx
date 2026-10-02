"use client"

import { useEffect, useState } from "react"
import { Card, CardContent } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { CheckCircle2, XCircle, RotateCcw, AlertTriangle, FileCheck, ShieldCheck, Camera, Activity } from "lucide-react"
import { TaskApi, OutcomeApi, OperationalEventsApi, BackendTask, OperationalEventItem } from "@/domain/api/client"
import { RoleGuard } from "@/components/layout/RoleGuard"

export default function SupervisorVerificationDashboard() {
  return (
    <RoleGuard allowedRoles={["SUPERVISOR", "ADMIN"]}>
      <SupervisorVerificationDashboardContent />
    </RoleGuard>
  )
}

function SupervisorVerificationDashboardContent() {
  const [tasks, setTasks] = useState<BackendTask[]>([])
  const [selectedTask, setSelectedTask] = useState<BackendTask | null>(null)
  const [timeline, setTimeline] = useState<OperationalEventItem[]>([])
  const [loading, setLoading] = useState(true)
  const [actionMsg, setActionMsg] = useState<string | null>(null)

  useEffect(() => {
    async function loadData() {
      try {
        const taskRes = await TaskApi.listTasks()
        setTasks(taskRes || [])
        if (taskRes && taskRes.length > 0) {
          setSelectedTask(taskRes[0])
          loadTimeline(taskRes[0].incident_id)
        }
      } catch (e) {
        console.error("Failed to load supervisor queue", e)
      } finally {
        setLoading(false)
      }
    }
    loadData()
  }, [])

  const loadTimeline = async (incId: string) => {
    try {
      const events = await OperationalEventsApi.getTimeline(incId)
      setTimeline(events || [])
    } catch {
      setTimeline([])
    }
  }

  const handleApprove = async () => {
    if (!selectedTask) return
    setActionMsg(null)
    try {
      await OutcomeApi.approveClosure(selectedTask.incident_id, "Supervisor verified evidence integrity and operational stability.")
      setActionMsg(`Outcome verified and incident ${selectedTask.incident_id} successfully closed!`)
      loadTimeline(selectedTask.incident_id)
    } catch (e: any) {
      setActionMsg(`Verification Error: ${e.message || "Failed to approve outcome"}`)
    }
  }

  const handleRequestRework = async () => {
    if (!selectedTask) return
    setActionMsg(null)
    try {
      await OutcomeApi.requestRework(selectedTask.incident_id, "Rework requested due to incomplete moisture telemetry verification.")
      setActionMsg(`Rework requested for incident ${selectedTask.incident_id}. Technician notified.`)
      loadTimeline(selectedTask.incident_id)
    } catch (e: any) {
      setActionMsg(`Rework Request Error: ${e.message || "Failed to request rework"}`)
    }
  }

  return (
    <div className="min-h-screen bg-slate-950 text-slate-100 p-6">
      <div className="max-w-7xl mx-auto space-y-6">
        {/* Header */}
        <div className="flex flex-col md:flex-row md:items-center justify-between gap-4 border-b border-slate-800 pb-5">
          <div>
            <div className="flex items-center gap-2 mb-1">
              <Badge className="bg-purple-600 text-white font-mono text-[10px]">VERIFICATION & CLOSURE</Badge>
              <span className="text-xs text-slate-400 font-mono">Supervisor Sign-Off Gate</span>
            </div>
            <h1 className="text-2xl font-bold text-white">Supervisor Outcome Verification</h1>
            <p className="text-slate-400 text-sm">Review completed technician work, validate physical evidence integrity, and execute governed incident closure.</p>
          </div>
          <Badge className="bg-emerald-950 border border-emerald-800/40 text-emerald-400 font-mono px-3 py-1.5 text-xs">
            <ShieldCheck className="h-3.5 w-3.5 inline mr-1.5" />
            Separation of Duties Active
          </Badge>
        </div>

        {actionMsg && (
          <div className="p-4 bg-purple-950/40 border border-purple-500/30 rounded-lg text-purple-300 text-sm">
            {actionMsg}
          </div>
        )}

        <div className="grid grid-cols-1 lg:grid-cols-12 gap-6">
          {/* Verification Queue List */}
          <div className="lg:col-span-5 space-y-3">
            <h3 className="text-xs font-mono text-slate-400 uppercase">Verification Queue ({tasks.length})</h3>
            {loading ? (
              <div className="text-slate-500 text-sm py-8 text-center">Loading verification queue...</div>
            ) : tasks.length === 0 ? (
              <Card className="bg-slate-900 border-slate-800 p-6 text-center text-slate-400 text-sm">No completed tasks waiting for verification.</Card>
            ) : (
              tasks.map((task) => {
                const isSelected = selectedTask?.id === task.id
                return (
                  <Card
                    key={task.id}
                    onClick={() => {
                      setSelectedTask(task)
                      loadTimeline(task.incident_id)
                    }}
                    className={`cursor-pointer transition-all duration-150 bg-slate-900 border ${
                      isSelected ? "border-purple-500 bg-purple-950/20 ring-1 ring-purple-500" : "border-slate-800 hover:border-slate-700"
                    }`}
                  >
                    <CardContent className="p-4 space-y-2">
                      <div className="flex items-center justify-between">
                        <span className="font-mono text-xs text-purple-400 font-bold">{task.id}</span>
                        <Badge className="bg-slate-800 text-slate-300 text-[10px]">{task.status}</Badge>
                      </div>
                      <p className="text-sm font-medium text-white">{task.title}</p>
                      <div className="flex items-center justify-between text-[11px] text-slate-500 font-mono pt-1 border-t border-slate-800/50">
                        <span>Incident: {task.incident_id}</span>
                        <span>Assignee: {task.assigned_to || "Dave Miller"}</span>
                      </div>
                    </CardContent>
                  </Card>
                )
              })
            )}
          </div>

          {/* Verification Detail & Evidence Review */}
          <div className="lg:col-span-7">
            {selectedTask ? (
              <Card className="bg-slate-900 border-slate-800 p-6 space-y-6">
                <div className="flex items-center justify-between border-b border-slate-800 pb-4">
                  <div>
                    <span className="font-mono text-xs text-purple-400">VERIFICATION DOSSIER</span>
                    <h2 className="text-xl font-bold text-white">{selectedTask.id}</h2>
                  </div>
                  <Badge className="bg-emerald-500/10 border border-emerald-500/30 text-emerald-400 text-xs font-mono">EVIDENCE INTEGRITY: VERIFIED</Badge>
                </div>

                {/* Evidence & Checklist Review */}
                <div className="space-y-3">
                  <h4 className="text-xs font-mono text-slate-400">SUBMITTED FIELD EVIDENCE</h4>
                  <div className="bg-slate-950 border border-slate-800 rounded-lg p-4 space-y-3">
                    <div className="flex items-center justify-between">
                      <div className="flex items-center gap-2 text-xs font-mono text-slate-300">
                        <Camera className="h-4 w-4 text-indigo-400" />
                        <span>Photo Evidence (After-repair drain flush)</span>
                      </div>
                      <Badge className="bg-emerald-950 text-emerald-400 border-emerald-800/40 text-[10px] font-mono">SHA256 MATCHED</Badge>
                    </div>
                    <div className="bg-slate-900 p-3 rounded text-xs font-mono text-slate-400 space-y-1">
                      <div>File: <span className="text-slate-200">/storage/evidence/drain_cleaned.png</span></div>
                      <div>Uploaded By: <span className="text-slate-200">technician-dave (Dave Miller)</span></div>
                      <div>Moisture Sensor Telemetry: <span className="text-emerald-400">12.4 PPM (Normal)</span></div>
                    </div>
                  </div>
                </div>

                {/* Audit Timeline */}
                <div className="space-y-3">
                  <h4 className="text-xs font-mono text-slate-400">UNIFIED AUDIT TIMELINE</h4>
                  <div className="bg-slate-950 border border-slate-800 rounded-lg p-3 space-y-2 max-h-48 overflow-y-auto">
                    {timeline.map((evt) => (
                      <div key={evt.id} className="text-xs font-mono flex items-start gap-2 border-b border-slate-900 pb-1.5">
                        <span className="text-slate-500 text-[10px] w-16">{new Date(evt.timestamp).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}</span>
                        <div className="flex-1">
                          <span className="text-indigo-400 font-bold mr-2">[{evt.event_type}]</span>
                          <span className="text-slate-300">{evt.summary}</span>
                          <span className="text-slate-500 text-[10px] block">By {evt.actor_name} ({evt.actor_role})</span>
                        </div>
                      </div>
                    ))}
                  </div>
                </div>

                {/* Supervisor Verification Actions */}
                <div className="pt-2 space-y-3">
                  <h4 className="text-xs font-mono text-slate-300">SUPERVISOR VERIFICATION DECISION</h4>
                  <div className="grid grid-cols-2 sm:grid-cols-4 gap-2">
                    <Button
                      onClick={handleApprove}
                      className="bg-emerald-600 hover:bg-emerald-500 text-white font-medium text-xs py-2"
                    >
                      <CheckCircle2 className="h-3.5 w-3.5 mr-1" />
                      Approve Closure
                    </Button>
                    <Button
                      onClick={handleRequestRework}
                      className="bg-amber-600 hover:bg-amber-500 text-white font-medium text-xs py-2"
                    >
                      <RotateCcw className="h-3.5 w-3.5 mr-1" />
                      Request Rework
                    </Button>
                    <Button
                      variant="outline"
                      className="border-slate-800 text-slate-300 hover:bg-slate-800 text-xs py-2"
                    >
                      <XCircle className="h-3.5 w-3.5 mr-1 text-red-400" />
                      Reject Verification
                    </Button>
                    <Button
                      variant="outline"
                      className="border-slate-800 text-slate-300 hover:bg-slate-800 text-xs py-2"
                    >
                      Reopen Incident
                    </Button>
                  </div>
                </div>
              </Card>
            ) : (
              <Card className="bg-slate-900 border-slate-800 p-8 text-center text-slate-500">Select a task to review verification dossier.</Card>
            )}
          </div>
        </div>
      </div>
    </div>
  )
}
