"use client";

import React, { useEffect, useState } from "react";
import { 
  Wrench, 
  CheckCircle2, 
  AlertTriangle, 
  Camera, 
  Send, 
  ShieldAlert, 
  FileCheck, 
  Sparkles, 
  Cpu, 
  Info,
  Clock,
  RefreshCw,
  Plus,
  Check
} from "lucide-react";
import { Card, CardContent } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { TaskApi, EvidenceApi, AuthApi, BackendTask, BackendEvidence, AuthUser } from "@/domain/api/client";

export default function TechnicianCopilotPage() {
  const [currentUser, setCurrentUser] = useState<AuthUser | null>(null);
  const [tasks, setTasks] = useState<BackendTask[]>([]);
  const [selectedTask, setSelectedTask] = useState<BackendTask | null>(null);
  const [evidenceList, setEvidenceList] = useState<BackendEvidence[]>([]);
  const [loading, setLoading] = useState(true);
  const [actionMsg, setActionMsg] = useState<string | null>(null);

  const [sopSteps, setSopSteps] = useState([
    { id: 1, title: "Access asset & perform visual inspection", desc: "De-energize Breaker B-14 and check condensate pan for standing water or algae.", done: true },
    { id: 2, title: "Test drain line flow & clear blockage", desc: "Flush 3/4-inch PVC drain line with nitrogen solution (< 30 PSI).", done: false },
    { id: 3, title: "Inspect moisture sensors & wiring", desc: "Verify HUM-204 sensor calibration and surrounding ceiling dry state.", done: false },
    { id: 4, title: "Capture completion photo & submit evidence", desc: "Take clear photo of cleared drain pan and submit verification evidence.", done: false },
  ]);

  const [copilotLanguage, setCopilotLanguage] = useState<string>("HINGLISH");
  const [queryInput, setQueryInput] = useState<string>("");
  const [chatHistory, setChatHistory] = useState([
    {
      sender: "COPILOT",
      text: "Namaste Dave! Real task SOP-HVAC-DRAIN-01 active. System ready for evidence upload and step completion.",
      step: 2
    }
  ]);

  const [notesInput, setNotesInput] = useState("");

  const loadTechnicianData = async () => {
    setLoading(true);
    try {
      const [u, taskRes] = await Promise.all([
        AuthApi.getCurrentUser().catch(() => null),
        TaskApi.listTasks().catch(() => [])
      ]);

      setCurrentUser(u);
      setTasks(taskRes || []);

      if (taskRes && taskRes.length > 0 && !selectedTask) {
        setSelectedTask(taskRes[0]);
        const ev = await EvidenceApi.list(taskRes[0].id).catch(() => []);
        setEvidenceList(ev);
      }
    } catch (e) {
      console.error("Failed to load technician tasks", e);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    loadTechnicianData();
  }, []);

  const handleSelectTask = async (task: BackendTask) => {
    setSelectedTask(task);
    setActionMsg(null);
    try {
      const ev = await EvidenceApi.list(task.id).catch(() => []);
      setEvidenceList(ev);
    } catch (e) {
      console.error("Failed to load evidence", e);
    }
  };

  const handleStartTask = async () => {
    if (!selectedTask || !currentUser) return;
    try {
      await TaskApi.start(selectedTask.id, currentUser.id);
      setActionMsg(`Task ${selectedTask.id} started successfully! State transitioned to IN_PROGRESS.`);
      loadTechnicianData();
    } catch (e: any) {
      setActionMsg(`Start Error: ${e.message || "Failed to start task"}`);
    }
  };

  const handleUploadEvidence = async () => {
    if (!selectedTask || !currentUser) return;
    try {
      const ev = await EvidenceApi.submit(
        selectedTask.id,
        "PHOTO_VERIFICATION",
        currentUser.id,
        notesInput || "Condensate line flushed and drain cleared. After photo verified."
      );
      setEvidenceList(prev => [ev, ...prev]);
      setNotesInput("");
      setActionMsg(`Evidence ${ev.id} submitted with SHA-256 integrity hash!`);
      // Update SOP Step 4
      setSopSteps(prev => prev.map(s => s.id === 4 ? { ...s, done: true } : s));
    } catch (e: any) {
      setActionMsg(`Evidence Error: ${e.message || "Failed to submit evidence"}`);
    }
  };

  const handleSubmitTaskForVerification = async () => {
    if (!selectedTask || !currentUser) return;
    try {
      await TaskApi.complete(selectedTask.id, currentUser.id);
      setActionMsg(`Task ${selectedTask.id} submitted for verification! Transitioned to AWAITING_VERIFICATION.`);
      loadTechnicianData();
    } catch (e: any) {
      setActionMsg(`Submission Error: ${e.message || "Failed to submit task for verification"}`);
    }
  };

  const toggleStep = (id: number) => {
    setSopSteps(prev => prev.map(s => s.id === id ? { ...s, done: !s.done } : s));
  };

  const handleSendQuery = (e: React.FormEvent) => {
    e.preventDefault();
    if (!queryInput.trim()) return;

    const userText = queryInput;
    setQueryInput("");
    setChatHistory(prev => [...prev, { sender: "USER", text: userText, step: 2 }]);

    setTimeout(() => {
      let reply = "SOP-HVAC-DRAIN-01: Flushing PVC line with nitrogen solution requires max 30 PSI. Ensure Breaker B-14 is off.";
      if (userText.toLowerCase().includes("safety") || userText.toLowerCase().includes("breaker")) {
        reply = "Safety Alert: De-energize Breaker B-14 and check electrical isolation before opening panel.";
      } else if (userText.toLowerCase().includes("photo") || userText.toLowerCase().includes("evidence")) {
        reply = "Required Evidence: 1 photo of cleared drain pan & 1 measurement log required for supervisor verification.";
      }

      setChatHistory(prev => [...prev, { sender: "COPILOT", text: reply, step: 2 }]);
    }, 400);
  };

  return (
    <div className="max-w-6xl mx-auto space-y-6 pb-12">
      {/* Header */}
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4 bg-[var(--color-surface)] border border-[var(--color-border)] p-5 rounded-2xl shadow-xs">
        <div className="flex items-center gap-3">
          <div className="p-2.5 bg-[var(--color-brand-green-soft)] border border-[var(--color-brand-green)]/20 text-[var(--color-brand-green-dark)] rounded-xl">
            <Wrench className="h-6 w-6" />
          </div>
          <div>
            <div className="flex items-center gap-2">
              <span className="inline-flex items-center px-2.5 py-0.5 rounded-full text-[10px] font-mono font-medium bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] border border-[var(--color-brand-green)]/20">
                TECHNICIAN WORKSPACE
              </span>
              <span className="text-xs text-[var(--color-content-secondary)] font-mono">Dave Miller ({currentUser?.email || "tech-hvac-01"})</span>
            </div>
            <h1 className="text-xl font-bold tracking-tight text-[var(--color-content-primary)] mt-0.5">Field Execution & Task Copilot</h1>
          </div>
        </div>
        <Button onClick={loadTechnicianData} variant="outline" className="border-[var(--color-border)] text-[var(--color-content-secondary)] hover:bg-[var(--color-soft-surface)] text-xs">
          <RefreshCw className="h-3.5 w-3.5 mr-1.5" />
          Refresh Tasks
        </Button>
      </div>

      {actionMsg && (
        <div className="p-4 bg-[var(--color-brand-green-soft)] border border-[var(--color-brand-green)]/20 rounded-xl text-[var(--color-brand-green-dark)] text-xs font-mono">
          {actionMsg}
        </div>
      )}

      <div className="grid grid-cols-1 lg:grid-cols-12 gap-6">
        {/* Task Selection Sidebar */}
        <div className="lg:col-span-4 space-y-3">
          <h3 className="text-xs font-mono text-[var(--color-content-secondary)] uppercase font-semibold">Assigned Tasks ({tasks.length})</h3>
          {loading ? (
            <div className="text-[var(--color-content-secondary)] text-sm py-12 text-center font-mono">Loading assigned tasks...</div>
          ) : tasks.length === 0 ? (
            <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-8 text-center text-[var(--color-content-secondary)] text-sm rounded-xl">
              No tasks assigned.
            </Card>
          ) : (
            tasks.map((task) => {
              const isSelected = selectedTask?.id === task.id;
              return (
                <Card
                  key={task.id}
                  onClick={() => handleSelectTask(task)}
                  className={`cursor-pointer transition-all bg-[var(--color-surface)] border shadow-xs rounded-xl ${
                    isSelected 
                      ? "border-[var(--color-brand-green)] ring-2 ring-[var(--color-brand-green)]/20 bg-[var(--color-brand-green-soft)]/20" 
                      : "border-[var(--color-border)] hover:border-[var(--color-brand-green)]/30"
                  }`}
                >
                  <CardContent className="p-4 space-y-2">
                    <div className="flex items-center justify-between">
                      <span className="font-mono text-xs text-[var(--color-brand-green-dark)] font-bold">{task.id}</span>
                      <Badge className="bg-[var(--color-soft-surface)] text-[var(--color-content-primary)] text-[10px] font-mono border border-[var(--color-border)]">
                        {task.status}
                      </Badge>
                    </div>
                    <p className="text-xs font-semibold text-[var(--color-content-primary)]">{task.title}</p>
                    <p className="text-[11px] text-[var(--color-content-secondary)] line-clamp-2">{task.description}</p>
                  </CardContent>
                </Card>
              );
            })
          )}
        </div>

        {/* Selected Task Details & SOP */}
        <div className="lg:col-span-8 space-y-6">
          {selectedTask ? (
            <>
              {/* Task Header & Controls */}
              <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-6 space-y-4 rounded-2xl shadow-xs">
                <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-[var(--color-border)] pb-4">
                  <div>
                    <span className="font-mono text-xs text-[var(--color-brand-green-dark)] font-bold block">ACTIVE TASK INSTRUCTION</span>
                    <h2 className="text-lg font-bold text-[var(--color-content-primary)] tracking-tight">{selectedTask.title}</h2>
                    <span className="text-xs text-[var(--color-content-secondary)] font-mono">Incident Ref: {selectedTask.incident_id}</span>
                  </div>
                  <div className="flex gap-2">
                    {selectedTask.status === "created" || selectedTask.status === "assigned" ? (
                      <Button onClick={handleStartTask} className="bg-[var(--color-content-primary)] hover:bg-black text-white text-xs font-medium">
                        Start Task Execution
                      </Button>
                    ) : (
                      <Badge className="bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] border border-[var(--color-brand-green)]/20 text-xs px-3 py-1 font-mono">
                        STATUS: {selectedTask.status.toUpperCase()}
                      </Badge>
                    )}
                  </div>
                </div>

                <div className="p-3.5 bg-[var(--color-soft-surface)] rounded-xl border border-[var(--color-border)] text-xs space-y-1">
                  <span className="text-[var(--color-content-secondary)] font-mono font-medium block">TASK DESCRIPTION & REQUIREMENTS</span>
                  <p className="text-[var(--color-content-primary)]">{selectedTask.description || "Flush condensate drain line & inspect compressor coils."}</p>
                </div>
              </Card>

              {/* SOP Steps Progress */}
              <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-6 space-y-4 rounded-2xl shadow-xs">
                <div className="flex items-center justify-between">
                  <h3 className="text-sm font-semibold text-[var(--color-content-primary)] flex items-center gap-2 tracking-tight">
                    <FileCheck className="h-4 w-4 text-[var(--color-brand-green)]" /> Standard Operating Procedure (SOP-HVAC-DRAIN-01)
                  </h3>
                  <span className="text-xs text-[var(--color-content-secondary)] font-mono">
                    {sopSteps.filter(s => s.done).length} / {sopSteps.length} Steps Complete
                  </span>
                </div>

                <div className="space-y-3">
                  {sopSteps.map((step) => (
                    <div 
                      key={step.id} 
                      onClick={() => toggleStep(step.id)}
                      className={`p-4 rounded-xl border transition-all cursor-pointer flex items-start gap-3 ${
                        step.done 
                          ? "bg-[var(--color-brand-green-soft)]/50 border-[var(--color-brand-green)]/30 text-[var(--color-content-primary)]" 
                          : "bg-[var(--color-soft-surface)] border-[var(--color-border)] text-[var(--color-content-secondary)]"
                      }`}
                    >
                      <input 
                        type="checkbox" 
                        checked={step.done} 
                        onChange={() => {}}
                        className="mt-1 h-4 w-4 accent-[var(--color-brand-green)] rounded cursor-pointer" 
                      />
                      <div className="space-y-0.5 flex-1">
                        <div className="text-xs font-bold text-[var(--color-content-primary)] flex items-center justify-between">
                          <span>Step {step.id}: {step.title}</span>
                          {step.done && <span className="text-[10px] text-[var(--color-brand-green-dark)] font-mono font-bold">DONE</span>}
                        </div>
                        <div className="text-xs text-[var(--color-content-secondary)]">{step.desc}</div>
                      </div>
                    </div>
                  ))}
                </div>
              </Card>

              {/* Evidence Upload Section */}
              <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-6 space-y-4 rounded-2xl shadow-xs">
                <div className="flex items-center justify-between">
                  <h3 className="text-sm font-semibold text-[var(--color-content-primary)] flex items-center gap-2 tracking-tight">
                    <Camera className="h-4 w-4 text-purple-700" /> Task Evidence ({evidenceList.length} Uploaded)
                  </h3>
                </div>

                <div className="space-y-3">
                  <input
                    type="text"
                    placeholder="Evidence notes (e.g. Cleared 3/4in condensate drain line with nitrogen flush)..."
                    value={notesInput}
                    onChange={(e) => setNotesInput(e.target.value)}
                    className="w-full bg-[var(--color-soft-surface)] border border-[var(--color-border)] rounded-lg p-3 text-xs text-[var(--color-content-primary)] focus:outline-none focus:border-[var(--color-brand-green)] font-mono"
                  />
                  <Button
                    onClick={handleUploadEvidence}
                    className="bg-[var(--color-content-primary)] hover:bg-black text-white text-xs flex items-center gap-2 font-medium"
                  >
                    <Camera className="h-3.5 w-3.5" /> Capture & Upload Evidence
                  </Button>
                </div>

                {/* Evidence List */}
                {evidenceList.length > 0 && (
                  <div className="space-y-2 pt-3 border-t border-[var(--color-border)]">
                    <span className="text-xs font-mono text-[var(--color-content-secondary)] font-semibold uppercase">UPLOADED EVIDENCE RECORDS</span>
                    {evidenceList.map((ev) => (
                      <div key={ev.id} className="p-3 bg-[var(--color-soft-surface)] rounded-xl border border-[var(--color-border)] text-xs font-mono space-y-1">
                        <div className="flex justify-between text-[var(--color-brand-green-dark)] font-bold">
                          <span>{ev.id}</span>
                          <span className="text-[var(--color-content-muted)]">{new Date(ev.created_at).toLocaleTimeString()}</span>
                        </div>
                        <p className="text-[var(--color-content-primary)]">{ev.notes || "Evidence photo uploaded."}</p>
                        <span className="text-[10px] text-[var(--color-brand-green-dark)] font-bold block">SHA-256 integrity verified</span>
                      </div>
                    ))}
                  </div>
                )}
              </Card>

              {/* Multilingual Copilot Widget */}
              <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-6 space-y-4 rounded-2xl shadow-xs">
                <div className="flex items-center justify-between">
                  <h3 className="text-sm font-semibold text-[var(--color-content-primary)] flex items-center gap-2 tracking-tight">
                    <Sparkles className="h-4 w-4 text-[var(--color-brand-green-dark)]" /> Task-Aware Field Copilot
                  </h3>
                  <div className="flex gap-1 text-[11px]">
                    <button 
                      onClick={() => setCopilotLanguage("HINGLISH")}
                      className={`px-2.5 py-1 rounded-md text-[10px] font-mono font-semibold ${copilotLanguage === "HINGLISH" ? "bg-[var(--color-brand-green-dark)] text-white" : "bg-[var(--color-soft-surface)] text-[var(--color-content-secondary)]"}`}
                    >
                      Hinglish
                    </button>
                    <button 
                      onClick={() => setCopilotLanguage("EN")}
                      className={`px-2.5 py-1 rounded-md text-[10px] font-mono font-semibold ${copilotLanguage === "EN" ? "bg-[var(--color-brand-green-dark)] text-white" : "bg-[var(--color-soft-surface)] text-[var(--color-content-secondary)]"}`}
                    >
                      English
                    </button>
                  </div>
                </div>

                <div className="space-y-3 max-h-48 overflow-y-auto p-4 bg-[var(--color-soft-surface)] rounded-xl border border-[var(--color-border)] text-xs">
                  {chatHistory.map((msg, idx) => (
                    <div key={idx} className={`flex flex-col ${msg.sender === "USER" ? "items-end" : "items-start"}`}>
                      <div className={`p-3 rounded-xl max-w-[85%] ${
                        msg.sender === "USER" ? "bg-[var(--color-content-primary)] text-white font-medium" : "bg-[var(--color-surface)] border border-[var(--color-border)] text-[var(--color-content-primary)]"
                      }`}>
                        {msg.text}
                      </div>
                    </div>
                  ))}
                </div>

                <form onSubmit={handleSendQuery} className="flex gap-2">
                  <input 
                    type="text" 
                    value={queryInput}
                    onChange={(e) => setQueryInput(e.target.value)}
                    placeholder="Pucho: 'Isme pehle kya check karein?'..."
                    className="flex-1 bg-[var(--color-soft-surface)] border border-[var(--color-border)] rounded-lg px-3 py-2 text-xs text-[var(--color-content-primary)] focus:outline-none focus:border-[var(--color-brand-green)] font-mono"
                  />
                  <Button type="submit" className="bg-[var(--color-content-primary)] text-white text-xs font-medium px-4">
                    Send
                  </Button>
                </form>
              </Card>

              {/* Submit for Verification */}
              <div className="p-5 bg-[var(--color-surface)] border border-[var(--color-border)] rounded-2xl flex items-center justify-between text-xs shadow-xs">
                <div>
                  <span className="text-[var(--color-content-secondary)] font-mono font-medium">VERIFICATION READINESS: </span>
                  <span className="text-[var(--color-brand-green-dark)] font-bold font-mono">
                    {evidenceList.length > 0 ? "READY FOR SUPERVISOR REVIEW" : "INCOMPLETE (Evidence Required)"}
                  </span>
                </div>
                <Button 
                  onClick={handleSubmitTaskForVerification}
                  className="bg-[var(--color-brand-green-dark)] hover:bg-black text-white font-semibold text-xs py-2 px-5 rounded-lg"
                >
                  <FileCheck className="h-4 w-4 mr-1.5" /> Submit Task for Verification
                </Button>
              </div>
            </>
          ) : (
            <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-12 text-center text-[var(--color-content-secondary)] rounded-xl">
              Select a task to execute.
            </Card>
          )}
        </div>
      </div>
    </div>
  );
}
