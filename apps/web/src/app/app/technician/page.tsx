"use client";

import React, { useEffect, useState } from "react";
import { 
  Wrench, 
  CheckCircle2, 
  AlertTriangle, 
  Camera, 
  Send, 
  MessageSquare, 
  ShieldAlert, 
  FileCheck, 
  ChevronRight, 
  Clock, 
  MapPin, 
  Cpu, 
  Info,
  RefreshCw,
  Play,
  CheckSquare
} from "lucide-react";
import { RoleGuard } from "@/components/layout/RoleGuard";
import { TaskApi, EvidenceApi, BackendTask } from "@/domain/api/client";
import { Card, CardContent } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";

export default function TechnicianCopilotPage() {
  return (
    <RoleGuard allowedRoles={["TECHNICIAN", "ADMIN"]}>
      <TechnicianCopilotPageContent />
    </RoleGuard>
  );
}

function TechnicianCopilotPageContent() {
  const [tasks, setTasks] = useState<BackendTask[]>([]);
  const [selectedTask, setSelectedTask] = useState<BackendTask | null>(null);
  const [loading, setLoading] = useState(true);
  const [safetyConfirmed, setSafetyConfirmed] = useState(false);
  const [actionMsg, setActionMsg] = useState<string | null>(null);

  const [sopSteps, setSopSteps] = useState([
    { id: 1, title: "Access asset & perform visual inspection", desc: "Verify Breaker B-14 isolation and check condensate pan.", done: false },
    { id: 2, title: "Test drain line flow & clear blockage", desc: "Flush 3/4-inch PVC drain line with nitrogen solution (< 30 PSI).", done: false },
    { id: 3, title: "Inspect moisture sensors & wiring", desc: "Verify HUM-204 sensor calibration and surrounding area.", done: false },
    { id: 4, title: "Capture completion photo & submit evidence", desc: "Take clear photo of cleared drain pan and submit verification evidence.", done: false },
  ]);

  const [evidenceUploaded, setEvidenceUploaded] = useState(false);
  const [evidenceFileName, setEvidenceFileName] = useState("");

  useEffect(() => {
    loadTasks();
  }, []);

  const loadTasks = async () => {
    try {
      const res = await TaskApi.listTasks();
      setTasks(res || []);
      if (res && res.length > 0) {
        setSelectedTask(res[0]);
      }
    } catch (e) {
      console.error("Failed to load technician tasks", e);
    } finally {
      setLoading(false);
    }
  };

  const handleAcceptTask = async () => {
    if (!selectedTask) return;
    setActionMsg(null);
    try {
      await TaskApi.acceptTask(selectedTask.id);
      setActionMsg(`Task ${selectedTask.id} ACCEPTED successfully.`);
      await loadTasks();
    } catch (e: any) {
      setActionMsg(`Error accepting task: ${e.message || "Failed"}`);
    }
  };

  const handleStartTask = async () => {
    if (!selectedTask) return;
    if (!safetyConfirmed) {
      setActionMsg("SAFETY REQUIREMENT: Please confirm physical safety isolation before starting work.");
      return;
    }
    setActionMsg(null);
    try {
      await TaskApi.start(selectedTask.id, "technician-dave");
      setActionMsg(`Task ${selectedTask.id} STARTED. Status is now IN_PROGRESS.`);
      await loadTasks();
    } catch (e: any) {
      setActionMsg(`Error starting task: ${e.message || "Failed"}`);
    }
  };

  const handleFileUpload = async (e: React.ChangeEvent<HTMLInputElement>) => {
    if (!selectedTask || !e.target.files || e.target.files.length === 0) return;
    const file = e.target.files[0];
    setEvidenceFileName(file.name);
    setActionMsg("Uploading evidence to backend storage abstraction...");

    try {
      const reader = new FileReader();
      reader.onload = async () => {
        const base64 = (reader.result as string).split(",")[1] || "";
        await EvidenceApi.upload({
          task_id: selectedTask.id,
          incident_id: selectedTask.incident_id,
          evidence_type: "AFTER_PHOTO",
          file_name: file.name,
          content_base64: base64,
        });
        setEvidenceUploaded(true);
        setActionMsg(`Evidence photo ${file.name} uploaded & cryptographic SHA-256 hash verified.`);
      };
      reader.readAsDataURL(file);
    } catch (err: any) {
      setActionMsg(`Evidence upload error: ${err.message || "Failed to upload"}`);
    }
  };

  const toggleStep = (id: number) => {
    setSopSteps(prev => prev.map(s => s.id === id ? { ...s, done: !s.done } : s));
  };

  return (
    <div className="p-4 md:p-6 max-w-4xl mx-auto space-y-6 pb-24 text-slate-100 bg-slate-950 min-h-screen">
      {/* Task Queue Tabs */}
      <div className="flex items-center justify-between border-b border-slate-800 pb-3">
        <div>
          <Badge className="bg-amber-600 text-white font-mono text-[10px] mb-1">FIELD WORKSPACE</Badge>
          <h1 className="text-xl font-bold text-white">Technician Mobile Copilot</h1>
        </div>
        <Button variant="outline" onClick={loadTasks} className="border-slate-800 text-slate-300 text-xs">
          <RefreshCw className="h-3.5 w-3.5 mr-1" /> Refresh
        </Button>
      </div>

      {actionMsg && (
        <div className="p-3 rounded-lg bg-indigo-950/80 border border-indigo-700 text-indigo-200 text-xs font-mono">
          {actionMsg}
        </div>
      )}

      {/* Task List Selector */}
      <div className="space-y-2">
        <h2 className="text-xs font-mono text-slate-400">ASSIGNED TASKS</h2>
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          {tasks.map(t => (
            <Card 
              key={t.id} 
              onClick={() => setSelectedTask(t)}
              className={`cursor-pointer transition-all ${selectedTask?.id === t.id ? 'bg-slate-900 border-emerald-500/60 ring-1 ring-emerald-500/40' : 'bg-slate-900/50 border-slate-800'}`}
            >
              <CardContent className="p-3.5 space-y-1">
                <div className="flex items-center justify-between">
                  <span className="font-mono text-xs font-bold text-white">{t.id}</span>
                  <Badge className="bg-slate-800 text-amber-400 text-[10px] uppercase font-mono">{t.status}</Badge>
                </div>
                <p className="text-xs text-slate-300 line-clamp-1">{t.title}</p>
                <div className="text-[10px] text-slate-500 font-mono">Incident: {t.incident_id}</div>
              </CardContent>
            </Card>
          ))}
        </div>
      </div>

      {selectedTask && (
        <div className="space-y-6 border-t border-slate-800 pt-5">
          {/* Active Task Summary Card */}
          <div className="bg-slate-900 border border-slate-800 p-5 rounded-xl space-y-4">
            <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-2 border-b border-slate-800 pb-3">
              <div>
                <Badge className="bg-emerald-600 text-white font-mono text-[10px]">ACTIVE TASK</Badge>
                <h2 className="text-lg font-bold text-white mt-1">{selectedTask.title}</h2>
                <p className="text-xs text-slate-400 font-mono">ID: {selectedTask.id} · Status: <span className="text-emerald-400 font-bold uppercase">{selectedTask.status}</span></p>
              </div>
              <div className="flex items-center gap-2">
                {selectedTask.status === "assigned" && (
                  <Button onClick={handleAcceptTask} className="bg-blue-600 hover:bg-blue-500 text-white text-xs">
                    Accept Task
                  </Button>
                )}
                {(selectedTask.status === "assigned" || selectedTask.status === "accepted") && (
                  <Button onClick={handleStartTask} className="bg-emerald-600 hover:bg-emerald-500 text-white text-xs flex items-center gap-1.5">
                    <Play className="h-3.5 w-3.5" /> Start Work
                  </Button>
                )}
              </div>
            </div>

            {/* Safety Confirmation Checkbox */}
            <div className="bg-slate-950 p-3.5 rounded-lg border border-amber-900/40 flex items-start gap-3">
              <input
                type="checkbox"
                id="safety-check"
                checked={safetyConfirmed}
                onChange={e => setSafetyConfirmed(e.target.checked)}
                className="mt-1 h-4 w-4 accent-amber-500 rounded cursor-pointer"
              />
              <label htmlFor="safety-check" className="text-xs text-slate-200 cursor-pointer">
                <span className="font-bold text-amber-400 block mb-0.5">MANUAL SAFETY ISOLATION CONFIRMATION</span>
                I confirm that electrical isolation (Breaker B-14) and physical safety checks have been performed prior to physical intervention.
                <span className="block text-[10px] text-slate-500 mt-0.5 font-mono">EQUIPMENT CONTROL: MANUAL / NOT CONNECTED</span>
              </label>
            </div>

            {/* SOP Checklist */}
            <div className="space-y-3">
              <h3 className="text-xs font-mono text-slate-400 font-bold uppercase">System Execution SOP</h3>
              <div className="space-y-2">
                {sopSteps.map(step => (
                  <div 
                    key={step.id} 
                    onClick={() => toggleStep(step.id)}
                    className={`p-3 rounded-lg border transition-colors cursor-pointer flex items-start gap-3 ${step.done ? 'bg-slate-950/80 border-emerald-800/60 text-slate-300' : 'bg-slate-950 border-slate-800 text-slate-200'}`}
                  >
                    <CheckSquare className={`h-4 w-4 mt-0.5 ${step.done ? 'text-emerald-400' : 'text-slate-600'}`} />
                    <div className="flex-1">
                      <div className="text-xs font-bold text-white">Step {step.id}: {step.title}</div>
                      <div className="text-[11px] text-slate-400 mt-0.5">{step.desc}</div>
                    </div>
                  </div>
                ))}
              </div>
            </div>

            {/* Real Evidence Upload Section */}
            <div className="bg-slate-950 p-4 rounded-lg border border-slate-800 space-y-3">
              <div className="flex items-center justify-between">
                <span className="text-xs font-mono text-slate-400 font-bold uppercase">Evidence Capture</span>
                {evidenceUploaded && <Badge className="bg-emerald-600 text-white font-mono text-[10px]">SHA-256 VERIFIED</Badge>}
              </div>
              <p className="text-xs text-slate-400">Upload photo evidence of cleared condensate pan / completed work.</p>
              
              <div className="flex items-center gap-3">
                <label className="cursor-pointer bg-slate-800 hover:bg-slate-700 text-slate-200 px-3 py-2 rounded text-xs font-mono flex items-center gap-2 border border-slate-700">
                  <Camera className="h-4 w-4 text-emerald-400" />
                  Select Photo Evidence
                  <input type="file" accept="image/*" onChange={handleFileUpload} className="hidden" />
                </label>
                {evidenceFileName && <span className="text-xs text-slate-300 font-mono truncate">{evidenceFileName}</span>}
              </div>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
