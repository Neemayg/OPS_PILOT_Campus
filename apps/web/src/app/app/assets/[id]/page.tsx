"use client";

import React, { useState } from "react";
import { useParams } from "next/navigation";
import { 
  Activity, 
  AlertTriangle, 
  CheckCircle2, 
  Clock, 
  Cpu, 
  Droplets, 
  Gauge, 
  TrendingUp, 
  ShieldCheck, 
  Thermometer, 
  Wrench, 
  Zap,
  Play,
  FileCheck,
  Brain,
  Layers,
  Sparkles
} from "lucide-react";

export default function AssetDetailPage() {
  const params = useParams();
  const assetId = (params?.id as string) || "AC-204";

  const [simActiveOption, setSimActiveOption] = useState<number>(1); // default INSPECT

  const whatIfOptions = [
    {
      name: "DO NOTHING",
      desc: "Defer maintenance and allow baseline operational drift",
      risk30d: "CRITICAL",
      slaRisk: "BREACH_HIGH_PROBABILITY",
      hours: 0,
      interruption: "No action today; structural water damage & severe emergency shutdown later.",
      approvals: []
    },
    {
      name: "INSPECT (Recommended)",
      desc: "Perform 1-hour non-invasive diagnostic inspection and drain line check",
      risk30d: "MODERATE",
      slaRisk: "LOW_SLA_RISK",
      hours: 1.0,
      interruption: "Minimal 15-minute scheduled compressor pause.",
      approvals: ["Facility Supervisor"]
    },
    {
      name: "PREVENTIVE ACTION",
      desc: "Flush condensate line, overhaul Inline trap, and replace water filter",
      risk30d: "STABLE",
      slaRisk: "ZERO_SLA_RISK",
      hours: 2.5,
      interruption: "Scheduled off-hours maintenance window.",
      approvals: ["Facility Manager", "Safety Officer"]
    }
  ];

  return (
    <div className="p-6 max-w-7xl mx-auto space-y-6">
      {/* Header */}
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4 border-b border-border pb-5">
        <div>
          <div className="flex items-center gap-2">
            <Cpu className="h-7 w-7 text-brand-primary animate-pulse" />
            <h1 className="text-2xl font-bold tracking-tight text-content-primary">
              Asset Digital State & Failure Intelligence: {assetId}
            </h1>
          </div>
          <p className="text-small text-content-secondary mt-1">
            Continuous operational awareness, telemetry trend analysis, failure risk forecasting, and governed preventive actions.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <span className="px-3 py-1 bg-amber-500/10 text-amber-500 rounded-full text-xs font-semibold border border-amber-500/20 flex items-center gap-1">
            <Activity className="h-3.5 w-3.5" /> HEALTH: AT_RISK
          </span>
          <span className="px-3 py-1 bg-rose-500/10 text-rose-500 rounded-full text-xs font-semibold border border-rose-500/20 flex items-center gap-1">
            <AlertTriangle className="h-3.5 w-3.5" /> HORIZON: NEAR_TERM
          </span>
          <span className="px-3 py-1 bg-blue-500/10 text-blue-400 rounded-full text-xs font-semibold border border-blue-500/20 flex items-center gap-1">
            <ShieldCheck className="h-3.5 w-3.5" /> HIGH_CONFIDENCE
          </span>
        </div>
      </div>

      {/* Grid Summary Cards */}
      <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
        <div className="bg-surface-elevated border border-border p-4 rounded-xl">
          <div className="text-xs text-content-secondary font-medium">Subsystem Component</div>
          <div className="text-base font-bold text-content-primary mt-1">Block B HVAC Condensate Branch</div>
          <div className="text-xs text-content-secondary mt-1">Location: LOC-ROOM-204</div>
        </div>
        <div className="bg-surface-elevated border border-border p-4 rounded-xl">
          <div className="text-xs text-content-secondary font-medium">Telemetry Trend</div>
          <div className="text-xl font-bold text-amber-500 mt-1 flex items-center gap-1">
            <TrendingUp className="h-5 w-5" /> RAPID_DEGRADATION
          </div>
          <div className="text-xs text-content-secondary mt-1">Slope +0.68 / sample over 30d window</div>
        </div>
        <div className="bg-surface-elevated border border-border p-4 rounded-xl">
          <div className="text-xs text-content-secondary font-medium">Failure Horizon</div>
          <div className="text-xl font-bold text-rose-500 mt-1 flex items-center gap-1">
            <Clock className="h-5 w-5" /> NEAR_TERM
          </div>
          <div className="text-xs text-content-secondary mt-1">Estimated window before overflow</div>
        </div>
        <div className="bg-surface-elevated border border-border p-4 rounded-xl">
          <div className="text-xs text-content-secondary font-medium">Recurrence History</div>
          <div className="text-2xl font-bold text-purple-400 mt-1">4 Incidents / 90d</div>
          <div className="text-xs text-content-secondary mt-1">Last inspection 74 days ago (Overdue)</div>
        </div>
      </div>

      {/* Main Content Grid */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        {/* Left 2 Columns: Risk Signals, Governed Recommendation & Telemetry Trend */}
        <div className="lg:col-span-2 space-y-6">

          {/* Explainable Failure Risk Signal Card */}
          <div className="bg-surface-elevated border border-amber-500/30 rounded-xl p-6 space-y-4 relative overflow-hidden">
            <div className="absolute top-0 right-0 w-32 h-32 bg-amber-500/5 rounded-full blur-2xl pointer-events-none" />
            <div className="flex items-center justify-between">
              <h3 className="text-base font-bold text-content-primary flex items-center gap-2">
                <AlertTriangle className="h-5 w-5 text-amber-500" /> Explainable Failure Risk Signal
              </h3>
              <span className="text-xs font-semibold px-2.5 py-0.5 bg-amber-500/20 text-amber-400 rounded-full border border-amber-500/30">
                ELEVATED RISK
              </span>
            </div>

            <div className="p-4 bg-surface rounded-lg border border-border space-y-3">
              <div className="flex flex-col md:flex-row justify-between md:items-center gap-2 text-small">
                <div>
                  <span className="text-xs text-content-secondary font-medium">POTENTIAL ISSUE:</span>
                  <div className="text-base font-bold text-content-primary">Drainage Subsystem Degradation</div>
                </div>
                <div>
                  <span className="text-xs text-content-secondary font-medium">RECOMMENDED NEXT STEP:</span>
                  <div className="text-sm font-semibold text-brand-primary flex items-center gap-1">
                    <Wrench className="h-4 w-4" /> Preventive Inspection & Drain Line Flush
                  </div>
                </div>
              </div>

              <div className="border-t border-border pt-3">
                <div className="text-xs font-semibold text-content-secondary mb-2">EMPIRICAL EVIDENCE & HISTORICAL FACTORS:</div>
                <ul className="grid grid-cols-1 md:grid-cols-2 gap-2 text-xs">
                  <li className="flex items-center gap-2 text-content-primary">
                    <span className="h-1.5 w-1.5 rounded-full bg-amber-500" /> 4 drainage incidents recorded in last 90 days
                  </li>
                  <li className="flex items-center gap-2 text-content-primary">
                    <span className="h-1.5 w-1.5 rounded-full bg-amber-500" /> 3 recent humidity threshold anomalies (86% max)
                  </li>
                  <li className="flex items-center gap-2 text-content-primary">
                    <span className="h-1.5 w-1.5 rounded-full bg-amber-500" /> Worsening anomaly recurrence frequency (+35% vs baseline)
                  </li>
                  <li className="flex items-center gap-2 text-content-primary">
                    <span className="h-1.5 w-1.5 rounded-full bg-amber-500" /> Last preventive inspection 74 days ago (Standard: 60d)
                  </li>
                </ul>
              </div>
            </div>
          </div>

          {/* Governed Preventive Maintenance Recommendation */}
          <div className="bg-surface-elevated border border-brand-primary/30 rounded-xl p-6 space-y-4">
            <div className="flex items-center justify-between">
              <h3 className="text-base font-bold text-content-primary flex items-center gap-2">
                <Brain className="h-5 w-5 text-brand-primary" /> Governed Preventive Recommendation
              </h3>
              <span className="text-xs font-semibold px-2.5 py-0.5 bg-emerald-500/20 text-emerald-400 rounded-full border border-emerald-500/30">
                PROPOSAL (STATUS: PROPOSED)
              </span>
            </div>

            <div className="p-4 bg-surface rounded-lg border border-border space-y-3">
              <div className="grid grid-cols-2 md:grid-cols-4 gap-4 text-xs">
                <div>
                  <span className="text-content-secondary font-medium">ACTION:</span>
                  <div className="font-bold text-content-primary mt-0.5">INSPECT</div>
                </div>
                <div>
                  <span className="text-content-secondary font-medium">URGENCY:</span>
                  <div className="font-bold text-amber-500 mt-0.5">HIGH</div>
                </div>
                <div>
                  <span className="text-content-secondary font-medium">REQUIRED TEAM:</span>
                  <div className="font-bold text-content-primary mt-0.5">HVAC Maintenance</div>
                </div>
                <div>
                  <span className="text-content-secondary font-medium">POLICY GOVERNANCE:</span>
                  <div className="font-bold text-emerald-400 mt-0.5">PERMITTED_REQUIRES_APPROVAL</div>
                </div>
              </div>

              <div className="text-xs text-content-secondary border-t border-border pt-3">
                <span className="font-semibold text-content-primary">EXPECTED CONSEQUENCE IF DEFERRED:</span> Condensate tray overflow causing ceiling moisture damage in Room 204.
              </div>

              <div className="flex justify-end border-t border-border pt-3">
                <button className="px-4 py-2 bg-brand-primary text-white text-xs font-semibold rounded-lg hover:bg-brand-primary/90 transition-colors flex items-center gap-1.5">
                  <FileCheck className="h-4 w-4" /> Submit Proposal to Policy Governance
                </button>
              </div>
            </div>
          </div>

          {/* Non-Destructive What-If Maintenance Simulation */}
          <div className="bg-surface-elevated border border-border rounded-xl p-6 space-y-4">
            <div className="flex items-center justify-between">
              <h3 className="text-base font-bold text-content-primary flex items-center gap-2">
                <Sparkles className="h-5 w-5 text-purple-400" /> Non-Destructive What-If Maintenance Simulation
              </h3>
              <span className="text-xs text-content-secondary italic">
                In-Memory Simulation · Zero Production State Mutation
              </span>
            </div>

            {/* Selector Tabs */}
            <div className="grid grid-cols-3 gap-2 p-1 bg-surface rounded-lg border border-border">
              {whatIfOptions.map((opt, idx) => (
                <button
                  key={opt.name}
                  onClick={() => setSimActiveOption(idx)}
                  className={`py-2 px-3 text-xs font-semibold rounded-md transition-all ${
                    simActiveOption === idx
                      ? "bg-brand-primary text-white shadow-sm"
                      : "text-content-secondary hover:text-content-primary"
                  }`}
                >
                  {opt.name}
                </button>
              ))}
            </div>

            {/* Active Simulation Option Card */}
            <div className="p-4 bg-surface rounded-lg border border-border space-y-3">
              <div className="flex justify-between items-center text-xs">
                <span className="text-content-secondary">{whatIfOptions[simActiveOption].desc}</span>
                <span className="font-bold text-purple-400">Workload: {whatIfOptions[simActiveOption].hours} hours</span>
              </div>

              <div className="grid grid-cols-1 md:grid-cols-2 gap-3 border-t border-border pt-3 text-xs">
                <div className="p-2.5 bg-surface-elevated rounded border border-border/60">
                  <div className="text-content-secondary font-medium">PROJECTED 30-DAY RISK</div>
                  <div className={`text-base font-bold mt-1 ${
                    whatIfOptions[simActiveOption].risk30d === "CRITICAL" ? "text-rose-500" :
                    whatIfOptions[simActiveOption].risk30d === "MODERATE" ? "text-amber-500" : "text-emerald-500"
                  }`}>
                    {whatIfOptions[simActiveOption].risk30d}
                  </div>
                </div>

                <div className="p-2.5 bg-surface-elevated rounded border border-border/60">
                  <div className="text-content-secondary font-medium">SLA CONSEQUENCE</div>
                  <div className="text-sm font-semibold text-content-primary mt-1">
                    {whatIfOptions[simActiveOption].slaRisk}
                  </div>
                </div>
              </div>

              <div className="text-xs text-content-secondary border-t border-border pt-2">
                <span className="font-semibold text-content-primary">OPERATIONAL INTERRUPTION:</span> {whatIfOptions[simActiveOption].interruption}
              </div>
            </div>
          </div>
        </div>

        {/* Right Column: Maintenance History Timeline & Institutional Memory */}
        <div className="space-y-6">
          {/* Maintenance History & Interval Intelligence */}
          <div className="bg-surface-elevated border border-border rounded-xl p-5 space-y-4">
            <h3 className="text-base font-bold text-content-primary flex items-center gap-2">
              <Clock className="h-5 w-5 text-brand-primary" /> Maintenance History & Relationship
            </h3>

            <div className="relative border-l-2 border-border ml-3 pl-5 space-y-4 text-small">
              <div>
                <div className="text-xs font-semibold text-emerald-500">14 Days Ago</div>
                <div className="font-medium text-content-primary">Preventive Drain Clean</div>
                <div className="text-xs text-content-secondary">By Dave Miller · Outcome: VERIFIED_SUCCESSFUL</div>
              </div>

              <div>
                <div className="text-xs font-semibold text-amber-500">45 Days Ago</div>
                <div className="font-medium text-content-primary">Corrective Moisture Sensor Calibration</div>
                <div className="text-xs text-content-secondary">By Sarah Jenkins · Outcome: RESOLVED</div>
              </div>

              <div>
                <div className="text-xs font-semibold text-purple-400">74 Days Ago</div>
                <div className="font-medium text-content-primary">Last Full Subsystem Inspection</div>
                <div className="text-xs text-content-secondary">Standard 60-day interval surpassed</div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
