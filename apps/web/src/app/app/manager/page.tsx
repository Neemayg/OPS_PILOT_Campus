"use client";

import { useEffect, useState } from "react";
import { Card, CardContent } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { 
  AlertCircle, 
  CheckCircle2, 
  Clock, 
  Users, 
  ShieldAlert, 
  ChevronRight, 
  UserCheck, 
  Bot,
  RefreshCw
} from "lucide-react";
import { IncidentApi, TaskApi, BackendIncident, BackendTask } from "@/domain/api/client";

export default function ManagerTriageDashboard() {
  const [incidents, setIncidents] = useState<BackendIncident[]>([]);
  const [tasks, setTasks] = useState<BackendTask[]>([]);
  const [selectedIncident, setSelectedIncident] = useState<BackendIncident | null>(null);
  const [assignee, setAssignee] = useState("technician-dave");
  const [priority, setPriority] = useState("HIGH");
  const [loading, setLoading] = useState(true);
  const [actionMsg, setActionMsg] = useState<string | null>(null);

  const loadData = async () => {
    setLoading(true);
    try {
      const [incRes, taskRes] = await Promise.all([
        IncidentApi.listIncidents(),
        TaskApi.listTasks().catch(() => [])
      ]);
      setIncidents(incRes || []);
      setTasks(taskRes || []);
      if (incRes && incRes.length > 0 && !selectedIncident) {
        setSelectedIncident(incRes[0]);
      }
    } catch (e) {
      console.error("Failed to load manager queue", e);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    loadData();
  }, []);

  const handleTriageAndAssign = async () => {
    if (!selectedIncident) return;
    setActionMsg(null);
    try {
      // 1. Understand & Context pipeline
      await IncidentApi.understandIncident(selectedIncident.id).catch(() => {});
      await IncidentApi.buildContext(selectedIncident.id).catch(() => {});
      await IncidentApi.evaluateDecision(selectedIncident.id).catch(() => {});
      await IncidentApi.evaluatePolicy(selectedIncident.id).catch(() => {});

      // 2. Create & Assign Task
      const taskRes = await TaskApi.createTask(selectedIncident.id, {
        title: `Work Package for ${selectedIncident.id}`,
        description: `Operational dispatch for ${selectedIncident.raw_signal || selectedIncident.signal}`,
      });

      await TaskApi.approveTask(taskRes.id);
      await TaskApi.assignTask(taskRes.id, assignee);

      setActionMsg(`Successfully triaged and assigned task ${taskRes.id} to Technician ${assignee}.`);
      loadData();
    } catch (e: any) {
      setActionMsg(`Triage Error: ${e.message || "Failed to process task assignment"}`);
    }
  };

  return (
    <div className="max-w-7xl mx-auto space-y-6">
      {/* Header */}
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4 border-b border-[var(--color-border)] pb-5">
        <div>
          <div className="flex items-center gap-2 mb-1">
            <span className="inline-flex items-center px-2.5 py-0.5 rounded-full text-[10px] font-mono font-medium bg-amber-100 text-amber-900 border border-amber-300">
              TRIAGE & OPERATIONS MANAGER
            </span>
            <span className="text-xs text-[var(--color-content-secondary)] font-mono">Department Workload Control</span>
          </div>
          <h1 className="text-2xl font-bold tracking-tight text-[var(--color-content-primary)]">Operational Triage Queue</h1>
          <p className="text-[var(--color-content-secondary)] text-sm mt-0.5">Validate reports, review AI-assisted categorizations, confirm priority, and assign field teams.</p>
        </div>
        <div className="flex items-center gap-3">
          <Button onClick={loadData} variant="outline" className="border-[var(--color-border)] text-[var(--color-content-secondary)] hover:bg-[var(--color-soft-surface)] text-xs">
            <RefreshCw className="h-3.5 w-3.5 mr-1.5" /> Refresh Queue
          </Button>
          <Badge className="bg-[var(--color-soft-surface)] border border-[var(--color-border)] text-[var(--color-content-primary)] font-mono px-3 py-1.5 text-xs">
            <Users className="h-3.5 w-3.5 text-amber-600 inline mr-1.5" />
            Active Techs: 4
          </Badge>
        </div>
      </div>

      {actionMsg && (
        <div className="p-4 bg-[var(--color-brand-green-soft)] border border-[var(--color-brand-green)]/20 rounded-xl text-[var(--color-brand-green-dark)] text-xs font-mono">
          {actionMsg}
        </div>
      )}

      <div className="grid grid-cols-1 lg:grid-cols-12 gap-6">
        {/* Incoming Queue List */}
        <div className="lg:col-span-5 space-y-3">
          <h3 className="text-xs font-mono text-[var(--color-content-secondary)] uppercase font-semibold">
            Incoming Signals ({incidents.length})
          </h3>
          {loading ? (
            <div className="text-[var(--color-content-secondary)] text-sm py-12 text-center font-mono">Loading triage queue...</div>
          ) : incidents.length === 0 ? (
            <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-8 text-center text-[var(--color-content-secondary)] text-sm rounded-xl">
              No incoming incidents in queue.
            </Card>
          ) : (
            incidents.map((inc) => {
              const isSelected = selectedIncident?.id === inc.id;
              return (
                <Card
                  key={inc.id}
                  onClick={() => setSelectedIncident(inc)}
                  className={`cursor-pointer transition-all bg-[var(--color-surface)] border shadow-xs rounded-xl ${
                    isSelected 
                      ? "border-[var(--color-brand-green)] ring-2 ring-[var(--color-brand-green)]/20 bg-[var(--color-brand-green-soft)]/20" 
                      : "border-[var(--color-border)] hover:border-[var(--color-brand-green)]/30"
                  }`}
                >
                  <CardContent className="p-4 space-y-2">
                    <div className="flex items-center justify-between">
                      <span className="font-mono text-xs text-[var(--color-brand-green-dark)] font-bold">{inc.id}</span>
                      <Badge className="bg-[var(--color-soft-surface)] text-[var(--color-content-primary)] text-[10px] font-mono border border-[var(--color-border)]">
                        {inc.status}
                      </Badge>
                    </div>
                    <p className="text-sm font-semibold text-[var(--color-content-primary)] line-clamp-2">{inc.raw_signal || inc.signal}</p>
                    <div className="flex items-center justify-between text-[11px] text-[var(--color-content-secondary)] font-mono pt-2 border-t border-[var(--color-border)]">
                      <span>Loc: {inc.location_id || "Main Campus"}</span>
                      <span>{new Date(inc.created_at).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}</span>
                    </div>
                  </CardContent>
                </Card>
              );
            })
          )}
        </div>

        {/* Triage Detail & AI Suggestion Panel */}
        <div className="lg:col-span-7">
          {selectedIncident ? (
            <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-6 space-y-6 rounded-2xl shadow-xs">
              <div className="flex items-center justify-between border-b border-[var(--color-border)] pb-4">
                <div>
                  <span className="font-mono text-xs text-[var(--color-brand-green-dark)] font-bold block">INCIDENT REVIEW</span>
                  <h2 className="text-xl font-bold text-[var(--color-content-primary)] tracking-tight">{selectedIncident.id}</h2>
                </div>
                <Badge className="bg-red-50 text-red-700 border border-red-200 text-xs font-mono">
                  PRIORITY ASSESSMENT
                </Badge>
              </div>

              {/* Problem Signal */}
              <div>
                <h4 className="text-xs font-mono text-[var(--color-content-secondary)] mb-1 font-semibold uppercase">REPORTED PROBLEM SIGNAL</h4>
                <p className="text-sm bg-[var(--color-soft-surface)] p-4 rounded-xl border border-[var(--color-border)] text-[var(--color-content-primary)] leading-relaxed">
                  "{selectedIncident.raw_signal || selectedIncident.signal}"
                </p>
              </div>

              {/* Explicitly Labeled AI Suggestion Box */}
              <div className="bg-[var(--color-brand-green-soft)]/40 border border-[var(--color-brand-green)]/20 rounded-xl p-4 space-y-3">
                <div className="flex items-center justify-between">
                  <div className="flex items-center gap-2">
                    <Bot className="h-4 w-4 text-[var(--color-brand-green-dark)]" />
                    <span className="text-xs font-mono font-bold text-[var(--color-brand-green-dark)]">AI-ASSISTED SUGGESTION</span>
                  </div>
                  <Badge className="bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] text-[10px] font-mono border border-[var(--color-brand-green)]/20">
                    NON-AUTHORITATIVE
                  </Badge>
                </div>
                <div className="grid grid-cols-2 gap-3 text-xs font-mono">
                  <div>
                    <span className="text-[var(--color-content-secondary)] block">Suggested Category:</span>
                    <span className="text-[var(--color-content-primary)] font-bold">HVAC / Moisture Leak</span>
                  </div>
                  <div>
                    <span className="text-[var(--color-content-secondary)] block">Suggested Team:</span>
                    <span className="text-[var(--color-content-primary)] font-bold">HVAC Team</span>
                  </div>
                  <div>
                    <span className="text-[var(--color-content-secondary)] block">Recommended Skill:</span>
                    <span className="text-[var(--color-content-primary)] font-bold">Drain Flushing & Electrical Safety</span>
                  </div>
                  <div>
                    <span className="text-[var(--color-content-secondary)] block">Estimated SLA:</span>
                    <span className="text-amber-700 font-bold">90 Minutes</span>
                  </div>
                </div>
              </div>

              {/* Manager Decision Override & Assignment */}
              <div className="space-y-4 pt-2 border-t border-[var(--color-border)]">
                <h4 className="text-xs font-mono text-[var(--color-content-primary)] font-semibold uppercase">CONFIRM PRIORITY & ASSIGN DISPATCH</h4>
                <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
                  <div>
                    <label className="block text-xs font-mono text-[var(--color-content-secondary)] mb-1 font-medium">CONFIRMED PRIORITY</label>
                    <select
                      value={priority}
                      onChange={(e) => setPriority(e.target.value)}
                      className="w-full bg-[var(--color-soft-surface)] border border-[var(--color-border)] rounded-lg px-3 py-2 text-xs text-[var(--color-content-primary)] font-mono"
                    >
                      <option value="CRITICAL">P1 - Critical Safety / Hazard</option>
                      <option value="HIGH">P2 - High Operational Risk</option>
                      <option value="MEDIUM">P3 - Routine Service Request</option>
                    </select>
                  </div>

                  <div>
                    <label className="block text-xs font-mono text-[var(--color-content-secondary)] mb-1 font-medium">ASSIGN TECHNICIAN</label>
                    <select
                      value={assignee}
                      onChange={(e) => setAssignee(e.target.value)}
                      className="w-full bg-[var(--color-soft-surface)] border border-[var(--color-border)] rounded-lg px-3 py-2 text-xs text-[var(--color-content-primary)] font-mono"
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
                    className="flex-1 bg-[var(--color-content-primary)] hover:bg-black text-white font-medium py-2.5 rounded-lg text-xs transition-colors"
                  >
                    Confirm Priority & Dispatch Technician
                  </Button>
                </div>
              </div>
            </Card>
          ) : (
            <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-12 text-center text-[var(--color-content-secondary)] rounded-xl">
              Select an incident from the queue to triage.
            </Card>
          )}
        </div>
      </div>
    </div>
  );
}
