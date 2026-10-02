"use client";

import React, { useState } from "react";
import { useParams } from "next/navigation";
import { 
  CheckCircle2, 
  AlertTriangle, 
  XCircle, 
  RotateCcw, 
  Clock, 
  FileCheck, 
  ShieldCheck, 
  Camera, 
  Cpu, 
  Activity, 
  TrendingUp, 
  ArrowRight,
  Brain,
  Layers,
  Sparkles
} from "lucide-react";

export default function OutcomeVerificationConsolePage() {
  const params = useParams();
  const incidentId = (params?.id as string) || "inc-204";

  const [decisionState, setDecisionState] = useState<string>("PROPOSED"); // PROPOSED, APPROVED, REWORK_REQUESTED, REOPENED
  const [closureRationale, setClosureRationale] = useState<string>("");

  const criteriaList = [
    { id: "crit-1", name: "All SOP-HVAC-DRAIN-01 Steps Completed", satisfied: true, reason: null },
    { id: "crit-2", name: "Before & After Photos Captured (SHA-256 verified)", satisfied: true, reason: null },
    { id: "crit-3", name: "No Unresolved Field Execution Deviations", satisfied: true, reason: null },
    { id: "crit-4", name: "Asset Telemetry Normalized (Humidity 45.0% vs max 65%)", satisfied: true, reason: null },
    { id: "crit-5", name: "Supervisor POL-201 Compliance Review", satisfied: true, reason: null }
  ];

  const handleApprove = () => {
    setDecisionState("APPROVED");
  };

  const handleRequestRework = () => {
    setDecisionState("REWORK_REQUESTED");
  };

  const handleReopen = () => {
    setDecisionState("REOPENED");
  };

  return (
    <div className="p-6 max-w-7xl mx-auto space-y-6">
      {/* Header */}
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4 border-b border-border pb-5">
        <div>
          <div className="flex items-center gap-2">
            <ShieldCheck className="h-7 w-7 text-emerald-400" />
            <h1 className="text-2xl font-bold tracking-tight text-content-primary">
              Outcome Verification & Closure Console: {incidentId}
            </h1>
          </div>
          <p className="text-small text-content-secondary mt-1">
            Deterministic verification criteria, multimodal evidence proof, asset state reconciliation, and governed closure audit trail.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <span className={`px-3 py-1 rounded-full text-xs font-semibold border flex items-center gap-1 ${
            decisionState === "APPROVED" 
              ? "bg-emerald-500/10 text-emerald-400 border-emerald-500/20" 
              : decisionState === "REWORK_REQUESTED" 
              ? "bg-amber-500/10 text-amber-500 border-amber-500/20" 
              : "bg-blue-500/10 text-blue-400 border-blue-500/20"
          }`}>
            <CheckCircle2 className="h-3.5 w-3.5" /> VERIFICATION: {decisionState === "APPROVED" ? "PASSED & CLOSED" : decisionState === "REWORK_REQUESTED" ? "REQUIRES REWORK" : "READY FOR VERIFICATION"}
          </span>
        </div>
      </div>

      {/* Grid Layout */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">

        {/* Left 2 Columns: Readiness, Evidence & Asset State Lifecycle */}
        <div className="lg:col-span-2 space-y-6">

          {/* Deterministic Verification Criteria Checklist */}
          <div className="bg-surface-elevated border border-border rounded-xl p-6 space-y-4">
            <div className="flex items-center justify-between">
              <h3 className="text-base font-bold text-content-primary flex items-center gap-2">
                <FileCheck className="h-5 w-5 text-brand-primary" /> Deterministic Verification Criteria
              </h3>
              <span className="text-xs text-emerald-400 font-semibold px-2 py-0.5 bg-emerald-500/10 rounded">
                DETERMINISTIC VERIFICATION (5/5 PASS)
              </span>
            </div>

            <div className="space-y-2.5">
              {criteriaList.map((crit) => (
                <div key={crit.id} className="p-3 bg-surface rounded-lg border border-border flex items-center justify-between text-xs">
                  <div className="flex items-center gap-2.5">
                    <CheckCircle2 className="h-4 w-4 text-emerald-400 shrink-0" />
                    <span className="font-semibold text-content-primary">{crit.name}</span>
                  </div>
                  <span className="text-emerald-400 font-bold text-[11px]">SATISFIED</span>
                </div>
              ))}
            </div>
          </div>

          {/* Multimodal Outcome Evidence & AI Interpretation */}
          <div className="bg-surface-elevated border border-border rounded-xl p-6 space-y-4">
            <h3 className="text-base font-bold text-content-primary flex items-center gap-2">
              <Camera className="h-5 w-5 text-purple-400" /> Outcome Verification Evidence
            </h3>

            <div className="grid grid-cols-1 md:grid-cols-2 gap-4 text-xs">
              <div className="p-3.5 bg-surface rounded-lg border border-border space-y-2">
                <div className="font-bold text-content-primary flex justify-between">
                  <span>BEFORE_PHOTO</span>
                  <span className="text-purple-400 font-mono text-[10px]">sha256-a1b2c3d4</span>
                </div>
                <div className="text-content-secondary">Captured by Dave Miller at 10:15 AM</div>
                <div className="p-2 bg-purple-500/10 border border-purple-500/20 rounded text-purple-300">
                  <span className="font-bold">AI-ASSISTED INTERPRETATION:</span> Visible standing water accumulation and condensate overflow tray blockage.
                </div>
              </div>

              <div className="p-3.5 bg-surface rounded-lg border border-border space-y-2">
                <div className="font-bold text-content-primary flex justify-between">
                  <span>AFTER_PHOTO</span>
                  <span className="text-purple-400 font-mono text-[10px]">sha256-e5f6g7h8</span>
                </div>
                <div className="text-content-secondary">Captured by Dave Miller at 10:45 AM</div>
                <div className="p-2 bg-emerald-500/10 border border-emerald-500/20 rounded text-emerald-300">
                  <span className="font-bold">AI-ASSISTED INTERPRETATION:</span> Clear drain pan with no standing water. Inline trap cleared and sensor dry.
                </div>
              </div>
            </div>
          </div>

          {/* Asset State Reconciliation Lifecycle Card */}
          <div className="bg-surface-elevated border border-border rounded-xl p-6 space-y-4">
            <h3 className="text-base font-bold text-content-primary flex items-center gap-2">
              <Activity className="h-5 w-5 text-emerald-400" /> Asset State Reconciliation
            </h3>

            <div className="p-4 bg-surface rounded-lg border border-border flex items-center justify-between text-xs">
              <div className="text-center">
                <div className="text-content-secondary font-medium">BEFORE INTERVENTION</div>
                <div className="text-base font-bold text-rose-500 mt-1">DEGRADED</div>
                <div className="text-[11px] text-content-secondary">Humidity 86.0% (Tray Leak)</div>
              </div>

              <ArrowRight className="h-5 w-5 text-content-secondary" />

              <div className="text-center">
                <div className="text-content-secondary font-medium">INTERVENTION</div>
                <div className="text-base font-bold text-brand-primary mt-1">DRAIN FLUSH</div>
                <div className="text-[11px] text-content-secondary">1.5h Technician Effort</div>
              </div>

              <ArrowRight className="h-5 w-5 text-content-secondary" />

              <div className="text-center">
                <div className="text-content-secondary font-medium">VERIFIED AFTER</div>
                <div className="text-base font-bold text-emerald-400 mt-1">HEALTHY</div>
                <div className="text-[11px] text-emerald-400">Humidity 45.0% (Normalized)</div>
              </div>
            </div>
          </div>

          {/* Operational Timeline */}
          <div className="bg-surface-elevated border border-border rounded-xl p-5 space-y-3">
            <h3 className="text-base font-bold text-content-primary flex items-center gap-2">
              <Clock className="h-5 w-5 text-brand-primary" /> Operational Lifecycle Timeline
            </h3>

            <div className="flex flex-wrap items-center gap-2 text-xs">
              <span className="px-2.5 py-1 bg-surface rounded border border-border text-content-secondary">Signal Ingested</span>
              <ArrowRight className="h-3.5 w-3.5 text-content-secondary" />
              <span className="px-2.5 py-1 bg-surface rounded border border-border text-content-secondary">Incident Fused</span>
              <ArrowRight className="h-3.5 w-3.5 text-content-secondary" />
              <span className="px-2.5 py-1 bg-surface rounded border border-border text-content-secondary">Plan Approved</span>
              <ArrowRight className="h-3.5 w-3.5 text-content-secondary" />
              <span className="px-2.5 py-1 bg-surface rounded border border-border text-content-secondary">Task Executed</span>
              <ArrowRight className="h-3.5 w-3.5 text-content-secondary" />
              <span className="px-2.5 py-1 bg-emerald-500/20 text-emerald-400 rounded border border-emerald-500/30 font-bold">Outcome Verified</span>
            </div>
          </div>
        </div>

        {/* Right Column: Governed Closure Decision Console */}
        <div className="space-y-6">
          <div className="bg-surface-elevated border border-brand-primary/30 rounded-xl p-6 space-y-4">
            <div className="flex items-center justify-between">
              <h3 className="text-base font-bold text-content-primary flex items-center gap-2">
                <Brain className="h-5 w-5 text-brand-primary" /> Governed Closure Console
              </h3>
            </div>

            <div className="p-3 bg-surface rounded border border-border space-y-2 text-xs">
              <div className="text-content-secondary">
                Decision Maker: <span className="font-bold text-content-primary">Ravi Kumar (SUPERVISOR)</span>
              </div>
              <div className="text-content-secondary">
                Policy Enforcement: <span className="font-bold text-emerald-400">POL-201 COMPLIANT</span>
              </div>
              <div className="text-content-secondary">
                SLA Outcome: <span className="font-bold text-emerald-400">SLA MET (0.25h Downtime)</span>
              </div>
            </div>

            <div className="space-y-2">
              <label className="text-xs font-semibold text-content-primary block">
                Supervisor Rationale & Audit Notes:
              </label>
              <textarea 
                value={closureRationale}
                onChange={(e) => setClosureRationale(e.target.value)}
                placeholder="Enter decision rationale for authoritative closure..."
                className="w-full h-20 p-2.5 bg-surface border border-border rounded-lg text-xs text-content-primary focus:outline-none focus:border-brand-primary"
              />
            </div>

            {decisionState === "APPROVED" ? (
              <div className="p-3 bg-emerald-500/10 border border-emerald-500/20 rounded-lg text-xs text-emerald-400 flex items-center gap-2 font-medium">
                <CheckCircle2 className="h-4 w-4" /> Incident Closed & Outcome Recorded in Institutional Memory!
              </div>
            ) : decisionState === "REWORK_REQUESTED" ? (
              <div className="p-3 bg-amber-500/10 border border-amber-500/20 rounded-lg text-xs text-amber-500 flex items-center gap-2 font-medium">
                <RotateCcw className="h-4 w-4" /> Rework Requested! Asset returned to DEGRADED state.
              </div>
            ) : (
              <div className="space-y-2">
                <button
                  onClick={handleApprove}
                  className="w-full py-2.5 bg-emerald-600 text-white text-xs font-semibold rounded-lg hover:bg-emerald-500 transition-colors flex items-center justify-center gap-1.5"
                >
                  <CheckCircle2 className="h-4 w-4" /> Approve Closure & Resolve Incident
                </button>

                <button
                  onClick={handleRequestRework}
                  className="w-full py-2.5 bg-amber-500/10 text-amber-500 border border-amber-500/20 text-xs font-semibold rounded-lg hover:bg-amber-500/20 transition-colors flex items-center justify-center gap-1.5"
                >
                  <RotateCcw className="h-4 w-4" /> Request Rework
                </button>

                <button
                  onClick={handleReopen}
                  className="w-full py-2.5 bg-rose-500/10 text-rose-400 border border-rose-500/20 text-xs font-semibold rounded-lg hover:bg-rose-500/20 transition-colors flex items-center justify-center gap-1.5"
                >
                  <XCircle className="h-4 w-4" /> Reopen Incident
                </button>
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
