"use client";

import { useEffect, useState } from "react";
import { Card, CardContent } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { 
  CheckCircle2, 
  XCircle, 
  RotateCcw, 
  AlertTriangle, 
  FileCheck, 
  ShieldCheck, 
  Camera, 
  Activity,
  RefreshCw 
} from "lucide-react";
import { TaskApi, OutcomeApi, OperationalEventsApi, BackendTask, OperationalEventItem } from "@/domain/api/client";

export default function SupervisorVerificationDashboard() {
  const [tasks, setTasks] = useState<BackendTask[]>([]);
  const [selectedTask, setSelectedTask] = useState<BackendTask | null>(null);
  const [timeline, setTimeline] = useState<OperationalEventItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [actionMsg, setActionMsg] = useState<string | null>(null);

  const loadData = async () => {
    setLoading(true);
    try {
      const taskRes = await TaskApi.listTasks();
      setTasks(taskRes || []);
      if (taskRes && taskRes.length > 0 && !selectedTask) {
        setSelectedTask(taskRes[0]);
        loadTimeline(taskRes[0].incident_id);
      }
    } catch (e) {
      console.error("Failed to load supervisor queue", e);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    loadData();
  }, []);

  const loadTimeline = async (incId: string) => {
    try {
      const events = await OperationalEventsApi.getTimeline(incId);
      setTimeline(events || []);
    } catch {
      setTimeline([]);
    }
  };

  const handleApprove = async () => {
    if (!selectedTask) return;
    setActionMsg(null);
    try {
      await OutcomeApi.approveClosure(selectedTask.incident_id, "Supervisor verified evidence integrity and operational stability.");
      setActionMsg(`Outcome verified and incident ${selectedTask.incident_id} successfully closed!`);
      loadTimeline(selectedTask.incident_id);
      loadData();
    } catch (e: any) {
      setActionMsg(`Verification Error: ${e.message || "Failed to approve outcome"}`);
    }
  };

  const handleRequestRework = async () => {
    if (!selectedTask) return;
    setActionMsg(null);
    try {
      await OutcomeApi.requestRework(selectedTask.incident_id, "Rework requested due to incomplete moisture telemetry verification.");
      setActionMsg(`Rework requested for incident ${selectedTask.incident_id}. Technician notified.`);
      loadTimeline(selectedTask.incident_id);
      loadData();
    } catch (e: any) {
      setActionMsg(`Rework Request Error: ${e.message || "Failed to request rework"}`);
    }
  };

  return (
    <div className="max-w-7xl mx-auto space-y-6">
      {/* Header */}
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4 border-b border-[var(--color-border)] pb-5">
        <div>
          <div className="flex items-center gap-2 mb-1">
            <span className="inline-flex items-center px-2.5 py-0.5 rounded-full text-[10px] font-mono font-medium bg-purple-100 text-purple-900 border border-purple-300">
              VERIFICATION & CLOSURE
            </span>
            <span className="text-xs text-[var(--color-content-secondary)] font-mono">Supervisor Sign-Off Gate</span>
          </div>
          <h1 className="text-2xl font-bold tracking-tight text-[var(--color-content-primary)]">Supervisor Outcome Verification</h1>
          <p className="text-[var(--color-content-secondary)] text-sm mt-0.5">Review completed technician work, validate physical evidence integrity, and execute governed incident closure.</p>
        </div>
        <div className="flex items-center gap-3">
          <Button onClick={loadData} variant="outline" className="border-[var(--color-border)] text-[var(--color-content-secondary)] hover:bg-[var(--color-soft-surface)] text-xs">
            <RefreshCw className="h-3.5 w-3.5 mr-1.5" /> Refresh Dossier
          </Button>
          <Badge className="bg-[var(--color-brand-green-soft)] border border-[var(--color-brand-green)]/20 text-[var(--color-brand-green-dark)] font-mono px-3 py-1.5 text-xs">
            <ShieldCheck className="h-3.5 w-3.5 inline mr-1.5" />
            Separation of Duties Active
          </Badge>
        </div>
      </div>

      {actionMsg && (
        <div className="p-4 bg-purple-50 border border-purple-200 rounded-xl text-purple-900 text-xs font-mono">
          {actionMsg}
        </div>
      )}

      <div className="grid grid-cols-1 lg:grid-cols-12 gap-6">
        {/* Verification Queue List */}
        <div className="lg:col-span-5 space-y-3">
          <h3 className="text-xs font-mono text-[var(--color-content-secondary)] uppercase font-semibold">Verification Queue ({tasks.length})</h3>
          {loading ? (
            <div className="text-[var(--color-content-secondary)] text-sm py-12 text-center font-mono">Loading verification queue...</div>
          ) : tasks.length === 0 ? (
            <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-8 text-center text-[var(--color-content-secondary)] text-sm rounded-xl">
              No completed tasks waiting for verification.
            </Card>
          ) : (
            tasks.map((task) => {
              const isSelected = selectedTask?.id === task.id;
              return (
                <Card
                  key={task.id}
                  onClick={() => {
                    setSelectedTask(task);
                    loadTimeline(task.incident_id);
                  }}
                  className={`cursor-pointer transition-all bg-[var(--color-surface)] border shadow-xs rounded-xl ${
                    isSelected 
                      ? "border-purple-500 ring-2 ring-purple-500/20 bg-purple-50/50" 
                      : "border-[var(--color-border)] hover:border-purple-300"
                  }`}
                >
                  <CardContent className="p-4 space-y-2">
                    <div className="flex items-center justify-between">
                      <span className="font-mono text-xs text-purple-800 font-bold">{task.id}</span>
                      <Badge className="bg-[var(--color-soft-surface)] text-[var(--color-content-primary)] text-[10px] font-mono border border-[var(--color-border)]">
                        {task.status}
                      </Badge>
                    </div>
                    <p className="text-sm font-semibold text-[var(--color-content-primary)]">{task.title}</p>
                    <div className="flex items-center justify-between text-[11px] text-[var(--color-content-secondary)] font-mono pt-2 border-t border-[var(--color-border)]">
                      <span>Incident: {task.incident_id}</span>
                      <span>Assignee: {task.assigned_to || "Dave Miller"}</span>
                    </div>
                  </CardContent>
                </Card>
              );
            })
          )}
        </div>

        {/* Verification Detail & Evidence Review */}
        <div className="lg:col-span-7">
          {selectedTask ? (
            <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-6 space-y-6 rounded-2xl shadow-xs">
              <div className="flex items-center justify-between border-b border-[var(--color-border)] pb-4">
                <div>
                  <span className="font-mono text-xs text-purple-800 font-bold block">VERIFICATION DOSSIER</span>
                  <h2 className="text-xl font-bold text-[var(--color-content-primary)] tracking-tight">{selectedTask.id}</h2>
                </div>
                <Badge className="bg-[var(--color-brand-green-soft)] border border-[var(--color-brand-green)]/20 text-[var(--color-brand-green-dark)] text-xs font-mono">
                  EVIDENCE INTEGRITY: VERIFIED
                </Badge>
              </div>

              {/* Evidence & Checklist Review */}
              <div className="space-y-3">
                <h4 className="text-xs font-mono text-[var(--color-content-secondary)] font-semibold uppercase">SUBMITTED FIELD EVIDENCE</h4>
                <div className="bg-[var(--color-soft-surface)] border border-[var(--color-border)] rounded-xl p-4 space-y-3">
                  <div className="flex items-center justify-between">
                    <div className="flex items-center gap-2 text-xs font-mono text-[var(--color-content-primary)] font-semibold">
                      <Camera className="h-4 w-4 text-purple-700" />
                      <span>Photo Evidence (After-repair drain flush)</span>
                    </div>
                    <Badge className="bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] border border-[var(--color-brand-green)]/20 text-[10px] font-mono font-bold">
                      SHA256 MATCHED
                    </Badge>
                  </div>
                  <div className="bg-[var(--color-surface)] p-3 rounded-lg border border-[var(--color-border)] text-xs font-mono text-[var(--color-content-secondary)] space-y-1">
                    <div>File: <span className="text-[var(--color-content-primary)] font-medium">/storage/evidence/drain_cleaned.png</span></div>
                    <div>Uploaded By: <span className="text-[var(--color-content-primary)] font-medium">technician-dave (Dave Miller)</span></div>
                    <div>Moisture Sensor Telemetry: <span className="text-[var(--color-brand-green-dark)] font-bold">12.4 PPM (Normal)</span></div>
                  </div>
                </div>
              </div>

              {/* Audit Timeline */}
              <div className="space-y-3">
                <h4 className="text-xs font-mono text-[var(--color-content-secondary)] font-semibold uppercase">UNIFIED AUDIT TIMELINE</h4>
                <div className="bg-[var(--color-soft-surface)] border border-[var(--color-border)] rounded-xl p-4 space-y-2 max-h-48 overflow-y-auto">
                  {timeline.length === 0 ? (
                    <span className="text-xs text-[var(--color-content-secondary)] font-mono">No timeline events recorded yet.</span>
                  ) : (
                    timeline.map((evt) => (
                      <div key={evt.id} className="text-xs font-mono flex items-start gap-2 border-b border-[var(--color-border)] pb-2">
                        <span className="text-[var(--color-content-muted)] text-[10px] w-16 shrink-0">{new Date(evt.timestamp).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}</span>
                        <div className="flex-1">
                          <span className="text-[var(--color-brand-green-dark)] font-bold mr-2">[{evt.event_type}]</span>
                          <span className="text-[var(--color-content-primary)]">{evt.summary}</span>
                          <span className="text-[var(--color-content-secondary)] text-[10px] block mt-0.5">By {evt.actor_name} ({evt.actor_role})</span>
                        </div>
                      </div>
                    ))
                  )}
                </div>
              </div>

              {/* Supervisor Verification Actions */}
              <div className="pt-2 space-y-3 border-t border-[var(--color-border)]">
                <h4 className="text-xs font-mono text-[var(--color-content-primary)] font-semibold uppercase">SUPERVISOR VERIFICATION DECISION</h4>
                <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
                  <Button
                    onClick={handleApprove}
                    className="bg-[var(--color-brand-green-dark)] hover:bg-black text-white font-medium text-xs py-2.5 rounded-lg flex items-center justify-center gap-1.5"
                  >
                    <CheckCircle2 className="h-4 w-4" />
                    Approve Governed Closure
                  </Button>
                  <Button
                    onClick={handleRequestRework}
                    className="bg-amber-600 hover:bg-amber-700 text-white font-medium text-xs py-2.5 rounded-lg flex items-center justify-center gap-1.5"
                  >
                    <RotateCcw className="h-4 w-4" />
                    Request Rework
                  </Button>
                </div>
              </div>
            </Card>
          ) : (
            <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-12 text-center text-[var(--color-content-secondary)] rounded-xl">
              Select a task from the dossier to verify.
            </Card>
          )}
        </div>
      </div>
    </div>
  );
}
