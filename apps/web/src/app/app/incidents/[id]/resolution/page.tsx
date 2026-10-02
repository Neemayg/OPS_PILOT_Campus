"use client";

import React, { useState } from "react";
import { useParams } from "next/navigation";
import { 
  GitBranch, 
  CheckCircle2, 
  Clock, 
  Users, 
  ShieldCheck, 
  Play, 
  Sliders, 
  AlertCircle, 
  FileCheck, 
  Check, 
  XCircle, 
  ChevronRight,
  HelpCircle,
  Sparkles,
  Lock
} from "lucide-react";

export default function ResolutionPlanPage() {
  const params = useParams();
  const incidentId = (params?.id as string) || "OP-112484";
  const [planStatus, setPlanStatus] = useState<"PROPOSED" | "APPROVED" | "IN_PROGRESS">("PROPOSED");

  const handleApprovePlan = () => {
    setPlanStatus("APPROVED");
  };

  const handleExecutePlan = () => {
    setPlanStatus("IN_PROGRESS");
  };

  return (
    <div className="p-6 max-w-7xl mx-auto space-y-6">
      {/* Header */}
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4 border-b border-border pb-5">
        <div>
          <div className="flex items-center gap-2">
            <GitBranch className="h-7 w-7 text-brand-primary animate-pulse" />
            <h1 className="text-2xl font-bold tracking-tight text-content-primary">
              Multi-Team Resolution Plan & Work Package Orchestration
            </h1>
          </div>
          <p className="text-small text-content-secondary mt-1">
            Governed task decomposition, execution dependencies, multi-team assignments, and evidence verification.
          </p>
        </div>
        <div className="flex items-center gap-2">
          {planStatus === "PROPOSED" && (
            <span className="px-3 py-1 bg-amber-500/10 text-amber-500 rounded-full text-xs font-semibold border border-amber-500/20">
              PROPOSED (Requires Supervisor Approval)
            </span>
          )}
          {planStatus === "APPROVED" && (
            <span className="px-3 py-1 bg-emerald-500/10 text-emerald-500 rounded-full text-xs font-semibold border border-emerald-500/20 flex items-center gap-1">
              <CheckCircle2 className="h-3.5 w-3.5" /> APPROVED BY SUPERVISOR
            </span>
          )}
          {planStatus === "IN_PROGRESS" && (
            <span className="px-3 py-1 bg-brand-primary/10 text-brand-primary rounded-full text-xs font-semibold border border-brand-primary/20 flex items-center gap-1">
              <Play className="h-3.5 w-3.5" /> WORK PACKAGE IN PROGRESS
            </span>
          )}
        </div>
      </div>

      {/* Plan Objective & Strategy Card */}
      <div className="bg-surface-elevated border border-border rounded-xl p-6 space-y-4 shadow-sm">
        <div className="flex items-center justify-between">
          <span className="text-xs font-mono text-content-secondary font-semibold">
            INCIDENT {incidentId} · RESOLUTION PLAN #PLAN-101
          </span>
          <span className="text-xs bg-brand-primary/10 text-brand-primary px-2.5 py-1 rounded font-semibold">
            Strategy: Preventive Resolution
          </span>
        </div>

        <h2 className="text-xl font-bold text-content-primary">
          Resolution Objective: Clear Block B Drainage Riser & Restore Room 204
        </h2>
        <p className="text-small text-content-secondary leading-relaxed">
          Preventive resolution selected due to recurring asset history (4 previous incidents in Block B) and shared condensate drainage subsystem risk.
        </p>

        <div className="grid grid-cols-1 md:grid-cols-4 gap-4 pt-2">
          <div className="bg-surface p-3 rounded-lg border border-border/50">
            <div className="text-xs text-content-secondary">Total Tasks</div>
            <div className="text-lg font-bold text-content-primary mt-0.5">4 Coordinated Tasks</div>
          </div>
          <div className="bg-surface p-3 rounded-lg border border-border/50">
            <div className="text-xs text-content-secondary">Participating Teams</div>
            <div className="text-lg font-bold text-brand-primary mt-0.5">3 Teams</div>
          </div>
          <div className="bg-surface p-3 rounded-lg border border-border/50">
            <div className="text-xs text-content-secondary">Execution Dependencies</div>
            <div className="text-lg font-bold text-amber-500 mt-0.5">4 Strict Prerequisites</div>
          </div>
          <div className="bg-surface p-3 rounded-lg border border-border/50">
            <div className="text-xs text-content-secondary">Policy Permissibility</div>
            <div className="text-lg font-bold text-emerald-500 mt-0.5">PERMITTED (POL-201)</div>
          </div>
        </div>

        {/* Action Controls */}
        <div className="flex items-center justify-between border-t border-border pt-4">
          <div className="text-xs text-content-secondary">
            Governance Requirement: Supervisor sign-off + Photo/Signature verification.
          </div>
          {planStatus === "PROPOSED" && (
            <button
              onClick={handleApprovePlan}
              className="flex items-center gap-1.5 px-4 py-2 bg-emerald-500 text-white hover:bg-emerald-600 rounded-md text-small font-semibold transition-colors shadow-sm"
            >
              <Check className="h-4 w-4" /> Approve Resolution Plan
            </button>
          )}
          {planStatus === "APPROVED" && (
            <button
              onClick={handleExecutePlan}
              className="flex items-center gap-1.5 px-4 py-2 bg-brand-primary text-white hover:bg-brand-primary/90 rounded-md text-small font-semibold transition-colors shadow-sm"
            >
              <Play className="h-4 w-4" /> Execute Work Package & Dispatch Tasks
            </button>
          )}
          {planStatus === "IN_PROGRESS" && (
            <span className="text-xs font-semibold text-emerald-500 flex items-center gap-1">
              <CheckCircle2 className="h-4 w-4" /> Work Package Dispatched to 3 Teams
            </span>
          )}
        </div>
      </div>

      {/* Dependency Graph & Coordinated Work Package Tasks */}
      <div className="bg-surface-elevated border border-border rounded-xl p-6 space-y-5">
        <div className="flex items-center justify-between">
          <h3 className="text-lg font-bold text-content-primary flex items-center gap-2">
            <Users className="h-5 w-5 text-brand-primary" /> Multi-Team Work Package Dependency Sequence
          </h3>
          <span className="text-xs text-content-secondary font-mono">
            Sequential & Parallel Task Graph
          </span>
        </div>

        <div className="space-y-4">
          {/* Task 1 */}
          <div className="p-4 bg-surface rounded-lg border border-border/50 flex flex-col md:flex-row md:items-center justify-between gap-4">
            <div className="space-y-1">
              <div className="flex items-center gap-2">
                <span className="px-2 py-0.5 rounded text-xs font-bold bg-emerald-500/10 text-emerald-500 border border-emerald-500/20">
                  TASK 1 (UNBLOCKED)
                </span>
                <span className="text-xs font-semibold text-content-secondary">HVAC Specialist Team · Tech: Dave Miller</span>
              </div>
              <h4 className="text-base font-bold text-content-primary">Inspect AC-204 Drain Line & Condensate Pump</h4>
              <p className="text-small text-content-secondary">Inspect physical drain line, condensate pump function, and clear local blockage.</p>
              <div className="text-xs text-content-secondary font-mono pt-1">Required Evidence: Before/After Photo · Tools: Drain Snake, Wet Vac</div>
            </div>
            <span className="px-3 py-1 bg-emerald-500/10 text-emerald-500 rounded text-xs font-bold border border-emerald-500/20 shrink-0">
              READY / IN PROGRESS
            </span>
          </div>

          <div className="flex justify-center">
            <ChevronRight className="h-5 w-5 text-content-secondary rotate-90" />
          </div>

          {/* Task 2 */}
          <div className="p-4 bg-surface rounded-lg border border-border/50 flex flex-col md:flex-row md:items-center justify-between gap-4 opacity-90">
            <div className="space-y-1">
              <div className="flex items-center gap-2">
                <span className="px-2 py-0.5 rounded text-xs font-bold bg-amber-500/10 text-amber-500 border border-amber-500/20 flex items-center gap-1">
                  <Lock className="h-3 w-3" /> TASK 2 (BLOCKED)
                </span>
                <span className="text-xs font-semibold text-content-secondary">Facilities Plumbing Team · Tech: Raj Patel</span>
              </div>
              <h4 className="text-base font-bold text-content-primary">Inspect Shared Block B Condensate Main Line</h4>
              <p className="text-small text-content-secondary">Inspect shared condensate branch line servicing Rooms 204 and 205 with borescope camera.</p>
              <div className="text-xs text-content-secondary font-mono pt-1">Prerequisite: Requires completion of Task 1</div>
            </div>
            <span className="px-3 py-1 bg-amber-500/10 text-amber-500 rounded text-xs font-bold border border-amber-500/20 shrink-0">
              WAITING ON PREREQUISITE
            </span>
          </div>

          <div className="flex justify-center">
            <ChevronRight className="h-5 w-5 text-content-secondary rotate-90" />
          </div>

          {/* Task 3 */}
          <div className="p-4 bg-surface rounded-lg border border-border/50 flex flex-col md:flex-row md:items-center justify-between gap-4 opacity-90">
            <div className="space-y-1">
              <div className="flex items-center gap-2">
                <span className="px-2 py-0.5 rounded text-xs font-bold bg-amber-500/10 text-amber-500 border border-amber-500/20 flex items-center gap-1">
                  <Lock className="h-3 w-3" /> TASK 3 (BLOCKED)
                </span>
                <span className="text-xs font-semibold text-content-secondary">Housekeeping & Environmental Services</span>
              </div>
              <h4 className="text-base font-bold text-content-primary">Dry & Restore Room 204 Affected Floor Area</h4>
              <p className="text-small text-content-secondary">Extract standing water, dry carpet area, and apply anti-microbial treatment.</p>
              <div className="text-xs text-content-secondary font-mono pt-1">Prerequisite: Requires completion of Task 1</div>
            </div>
            <span className="px-3 py-1 bg-amber-500/10 text-amber-500 rounded text-xs font-bold border border-amber-500/20 shrink-0">
              WAITING ON PREREQUISITE
            </span>
          </div>

          <div className="flex justify-center">
            <ChevronRight className="h-5 w-5 text-content-secondary rotate-90" />
          </div>

          {/* Task 4 */}
          <div className="p-4 bg-surface rounded-lg border border-border/50 flex flex-col md:flex-row md:items-center justify-between gap-4 opacity-90">
            <div className="space-y-1">
              <div className="flex items-center gap-2">
                <span className="px-2 py-0.5 rounded text-xs font-bold bg-blue-500/10 text-blue-400 border border-blue-500/20 flex items-center gap-1">
                  <FileCheck className="h-3 w-3" /> TASK 4 (VERIFICATION)
                </span>
                <span className="text-xs font-semibold text-content-secondary">Facilities Management · Supervisor: Ravi Kumar</span>
              </div>
              <h4 className="text-base font-bold text-content-primary">Supervisor Final Inspection & Room Verification</h4>
              <p className="text-small text-content-secondary">Verify HVAC operational test, zero leakage, dry floor, and sign off room restoration.</p>
              <div className="text-xs text-content-secondary font-mono pt-1">Prerequisite: Requires completion of Task 2 & Task 3</div>
            </div>
            <span className="px-3 py-1 bg-blue-500/10 text-blue-400 rounded text-xs font-bold border border-blue-500/20 shrink-0">
              SUPERVISOR VERIFICATION
            </span>
          </div>
        </div>
      </div>
    </div>
  );
}
