"use client";

import React, { useState } from "react";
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
  Sparkles, 
  Clock, 
  MapPin, 
  Cpu, 
  Info,
  Mic,
  RefreshCw,
  WifiOff
} from "lucide-react";

export default function TechnicianCopilotPage() {
  const [activeStepIndex, setActiveStepIndex] = useState<number>(1);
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
      text: "Namaste Dave! System SOP-HVAC-DRAIN-01 active for asset AC-204. Aapka agla step: Step 2 (Test drain line flow & clear blockage). Koi sawal ho toh pucho!",
      step: 2
    }
  ]);

  const [evidenceSubmitted, setEvidenceSubmitted] = useState(false);
  const [deviationReported, setDeviationReported] = useState(false);

  const toggleStep = (id: number) => {
    setSopSteps(prev => prev.map(s => s.id === id ? { ...s, done: !s.done } : s));
  };

  const handleSendQuery = (e: React.FormEvent) => {
    e.preventDefault();
    if (!queryInput.trim()) return;

    const userText = queryInput;
    setQueryInput("");

    setChatHistory(prev => [...prev, { sender: "USER", text: userText, step: activeStepIndex }]);

    setTimeout(() => {
      let reply = "SOP-HVAC-DRAIN-01 Step 2 ke according: Nitrogen flush karte waqt pressure 30 PSI se zyada nahi hona chahiye. Before Photo pehle upload kar dein.";
      if (userText.toLowerCase().includes("safety") || userText.toLowerCase().includes("breaker")) {
        reply = "Safety Mandatory: Unit kholne se pehle Breaker B-14 off karein aur rubber gloves pehnein.";
      } else if (userText.toLowerCase().includes("photo") || userText.toLowerCase().includes("evidence")) {
        reply = "Required Evidence: Ready for verification ke liye 1 Before Photo aur 1 After Photo mandatory hain.";
      }

      setChatHistory(prev => [...prev, {
        sender: "COPILOT",
        text: reply,
        step: 2
      }]);
    }, 400);
  };

  const handleUploadPhoto = () => {
    setEvidenceSubmitted(true);
  };

  const handleReportDeviation = () => {
    setDeviationReported(true);
  };

  return (
    <div className="p-4 md:p-6 max-w-4xl mx-auto space-y-6 pb-24">
      {/* Mobile-Friendly Header */}
      <div className="bg-surface-elevated border border-border p-4 rounded-xl space-y-3">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <Wrench className="h-6 w-6 text-brand-primary" />
            <div>
              <h1 className="text-lg font-bold text-content-primary">Technician Copilot</h1>
              <p className="text-xs text-content-secondary">Assigned: Dave Miller · Task #task-wp-101</p>
            </div>
          </div>
          <div className="flex items-center gap-1 text-xs text-emerald-400 font-semibold bg-emerald-500/10 px-2.5 py-1 rounded-full border border-emerald-500/20">
            <CheckCircle2 className="h-3.5 w-3.5" /> ONLINE & SYNCED
          </div>
        </div>

        {/* Task Context Card */}
        <div className="p-3 bg-surface rounded-lg border border-border space-y-2 text-xs">
          <div className="flex justify-between items-center">
            <span className="font-bold text-content-primary text-sm flex items-center gap-1.5">
              <Cpu className="h-4 w-4 text-brand-primary" /> AC-204 (Server Room 204)
            </span>
            <span className="px-2 py-0.5 bg-rose-500/10 text-rose-400 font-bold rounded">SLA: 45 MINS REMAINING</span>
          </div>
          <p className="text-content-secondary">
            <span className="font-semibold text-content-primary">Known Issue:</span> High humidity (86%) & active condensate tray water leakage.
          </p>
          <div className="flex flex-wrap gap-2 pt-1 border-t border-border/60 text-[11px] text-amber-400">
            <span className="flex items-center gap-1"><ShieldAlert className="h-3.5 w-3.5" /> De-energize Breaker B-14</span>
            <span className="flex items-center gap-1"><Info className="h-3.5 w-3.5" /> Max Nitrogen 30 PSI</span>
          </div>
        </div>
      </div>

      {/* Step-Aware SOP Procedure Guidance */}
      <div className="bg-surface-elevated border border-border rounded-xl p-5 space-y-4">
        <div className="flex items-center justify-between">
          <h2 className="text-base font-bold text-content-primary flex items-center gap-2">
            <FileCheck className="h-5 w-5 text-brand-primary" /> SOP-HVAC-DRAIN-01 Step Progress
          </h2>
          <span className="text-xs text-content-secondary font-medium">
            {sopSteps.filter(s => s.done).length} / {sopSteps.length} Steps Done
          </span>
        </div>

        <div className="space-y-3">
          {sopSteps.map((step) => (
            <div 
              key={step.id} 
              onClick={() => toggleStep(step.id)}
              className={`p-3.5 rounded-lg border transition-all cursor-pointer flex items-start gap-3 ${
                step.done 
                  ? "bg-emerald-500/5 border-emerald-500/30 text-content-primary" 
                  : "bg-surface border-border hover:border-brand-primary/50 text-content-secondary"
              }`}
            >
              <input 
                type="checkbox" 
                checked={step.done} 
                onChange={() => {}}
                className="mt-1 h-4 w-4 accent-emerald-500 rounded" 
              />
              <div className="space-y-0.5 flex-1">
                <div className="text-xs font-bold text-content-primary flex items-center justify-between">
                  <span>Step {step.id}: {step.title}</span>
                  {step.done && <span className="text-[10px] text-emerald-400 font-semibold">COMPLETED</span>}
                </div>
                <div className="text-xs text-content-secondary">{step.desc}</div>
              </div>
            </div>
          ))}
        </div>
      </div>

      {/* Field Evidence & AI Interpretation Viewer */}
      <div className="bg-surface-elevated border border-border rounded-xl p-5 space-y-4">
        <div className="flex items-center justify-between">
          <h2 className="text-base font-bold text-content-primary flex items-center gap-2">
            <Camera className="h-5 w-5 text-purple-400" /> Multimodal Field Evidence
          </h2>
          <button 
            onClick={handleUploadPhoto}
            className="px-3 py-1.5 bg-brand-primary text-white text-xs font-semibold rounded-lg hover:bg-brand-primary/90 flex items-center gap-1.5"
          >
            <Camera className="h-4 w-4" /> Capture Photo
          </button>
        </div>

        <div className="p-3 bg-surface rounded-lg border border-border space-y-2 text-xs">
          <div className="flex justify-between items-center font-semibold text-content-primary">
            <span>BEFORE_PHOTO · ac204_tray_before.jpg</span>
            <span className="text-purple-400 font-mono text-[10px]">sha256-8f92a10c</span>
          </div>

          <div className="p-2.5 bg-purple-500/10 border border-purple-500/20 rounded text-purple-300">
            <span className="font-bold">AI-ASSISTED INTERPRETATION:</span> Visible standing water accumulation and minor algae buildup near drain pan outlet connection.
          </div>

          {evidenceSubmitted && (
            <div className="p-2.5 bg-emerald-500/10 border border-emerald-500/20 rounded text-emerald-400 font-semibold flex items-center gap-1.5">
              <CheckCircle2 className="h-4 w-4" /> AFTER_PHOTO Uploaded! SHA-256 Hash verified.
            </div>
          )}
        </div>
      </div>

      {/* Multilingual Task-Aware AI Copilot Chat Widget */}
      <div className="bg-surface-elevated border border-brand-primary/30 rounded-xl p-5 space-y-4">
        <div className="flex items-center justify-between">
          <h2 className="text-base font-bold text-content-primary flex items-center gap-2">
            <Sparkles className="h-5 w-5 text-brand-primary" /> Task-Aware Field Copilot
          </h2>

          <div className="flex items-center gap-1 text-xs">
            <button 
              onClick={() => setCopilotLanguage("HINGLISH")}
              className={`px-2 py-0.5 rounded text-[11px] font-semibold ${copilotLanguage === "HINGLISH" ? "bg-brand-primary text-white" : "bg-surface text-content-secondary"}`}
            >
              Hinglish
            </button>
            <button 
              onClick={() => setCopilotLanguage("EN")}
              className={`px-2 py-0.5 rounded text-[11px] font-semibold ${copilotLanguage === "EN" ? "bg-brand-primary text-white" : "bg-surface text-content-secondary"}`}
            >
              English
            </button>
          </div>
        </div>

        {/* Chat Log */}
        <div className="space-y-3 max-h-60 overflow-y-auto p-3 bg-surface rounded-lg border border-border text-xs">
          {chatHistory.map((msg, idx) => (
            <div key={idx} className={`flex flex-col ${msg.sender === "USER" ? "items-end" : "items-start"}`}>
              <div className={`p-2.5 rounded-lg max-w-[85%] ${
                msg.sender === "USER" 
                  ? "bg-brand-primary text-white font-medium" 
                  : "bg-surface-elevated border border-border text-content-primary"
              }`}>
                {msg.text}
              </div>
            </div>
          ))}
        </div>

        {/* Query Input */}
        <form onSubmit={handleSendQuery} className="flex gap-2">
          <input 
            type="text" 
            value={queryInput}
            onChange={(e) => setQueryInput(e.target.value)}
            placeholder="Pucho: 'Isme pehle kya check karein?'..."
            className="flex-1 bg-surface border border-border rounded-lg px-3 py-2 text-xs text-content-primary focus:outline-none focus:border-brand-primary"
          />
          <button 
            type="submit"
            className="px-4 py-2 bg-brand-primary text-white text-xs font-semibold rounded-lg hover:bg-brand-primary/90 flex items-center gap-1"
          >
            <Send className="h-3.5 w-3.5" /> Send
          </button>
        </form>
      </div>

      {/* Bottom Bar: Deviation Report & Verification Status */}
      <div className="bg-surface-elevated border border-border p-4 rounded-xl flex flex-col sm:flex-row items-center justify-between gap-3 text-xs">
        <div>
          <span className="font-semibold text-content-primary">VERIFICATION READINESS: </span>
          <span className="text-emerald-400 font-bold">
            {evidenceSubmitted ? "READY FOR VERIFICATION" : "INCOMPLETE (Requires After Photo)"}
          </span>
        </div>

        <div className="flex items-center gap-2">
          <button 
            onClick={handleReportDeviation}
            className="px-3 py-2 bg-amber-500/10 text-amber-500 border border-amber-500/20 font-semibold rounded-lg hover:bg-amber-500/20 flex items-center gap-1"
          >
            <AlertTriangle className="h-4 w-4" /> {deviationReported ? "Deviation Reported" : "Report Deviation"}
          </button>

          <button className="px-4 py-2 bg-emerald-600 text-white font-semibold rounded-lg hover:bg-emerald-500 flex items-center gap-1.5">
            <FileCheck className="h-4 w-4" /> Submit Task
          </button>
        </div>
      </div>
    </div>
  );
}
