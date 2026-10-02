"use client";

import React, { useState } from "react";
import { 
  Activity, 
  AlertTriangle, 
  CheckCircle2, 
  Clock, 
  Cpu, 
  Layers, 
  ShieldCheck, 
  Wrench, 
  Building2, 
  Sparkles, 
  Brain, 
  FileCheck, 
  ListFilter,
  Users,
  MapPin,
  TrendingUp,
  Sliders
} from "lucide-react";

export default function PreventivePlanningPage() {
  const [selectedStrategy, setSelectedStrategy] = useState<string>("BATCH_BY_LOCATION");
  const [planApproved, setPlanApproved] = useState<boolean>(false);

  const priorityQueue = [
    {
      id: "q-1",
      asset: "AC-204",
      name: "AC Unit Block B Room 204",
      location: "LOC-ROOM-204",
      subsystem: "HVAC Drainage Branch",
      risk: "ELEVATED",
      score: 94.5,
      action: "Preventive Inspection & Drain Line Flush",
      team: "HVAC Maintenance",
      skill: "DRAIN_LINE_FLUSH",
      effort: "1.5h",
      overdue: "14 days overdue",
      evidence: [
        "4 drainage incidents / 90 days",
        "3 recent humidity anomalies (86% max)",
        "Last inspection 74 days ago (Standard: 60d)"
      ]
    },
    {
      id: "q-2",
      asset: "PUMP-17",
      name: "Basement Booster Pump #17",
      location: "LOC-BASEMENT-PUMP",
      subsystem: "Plumbing & Hydraulics",
      risk: "HIGH",
      score: 88.0,
      action: "Vibration Analysis & Bearing Re-lubrication",
      team: "Plumbing Specialist",
      skill: "PUMP_OVERHAUL",
      effort: "2.0h",
      overdue: "5 days overdue",
      evidence: [
        "Vibration trend slope +0.12 mm/s",
        "Bearing temperature drift +3.5°C"
      ]
    },
    {
      id: "q-3",
      asset: "GEN-03",
      name: "Emergency Backup Generator #3",
      location: "LOC-SERVICE-BAY",
      subsystem: "Electrical Backup",
      risk: "WATCH",
      score: 72.0,
      action: "Routine Load Test & Battery Inspection",
      team: "Electrical Maintenance",
      skill: "HIGH_VOLTAGE_TEST",
      effort: "1.0h",
      overdue: "21 days overdue",
      evidence: [
        "Quarterly load test overdue by 21 days",
        "No active sensor telemetry anomalies"
      ]
    }
  ];

  const strategies = [
    {
      id: "RISK_FIRST",
      name: "Risk-First Priority",
      desc: "Dispatches highest-risk assets immediately regardless of location",
      tasks: 3,
      laborHours: 4.5,
      disruption: "Moderate (3 separate tenant visits)",
      slaRisk: "Zero SLA Risk"
    },
    {
      id: "BATCH_BY_LOCATION",
      name: "Location Batched (Recommended)",
      desc: "Groups tasks by building/floor into single technician visits",
      tasks: 3,
      laborHours: 2.5,
      disruption: "Minimal (Single off-hours window)",
      slaRisk: "Low SLA Risk"
    },
    {
      id: "MINIMUM_DISRUPTION",
      name: "Minimum Disruption",
      desc: "Schedules work exclusively during off-peak weekend windows",
      tasks: 2,
      laborHours: 2.0,
      disruption: "Lowest (Weekend only)",
      slaRisk: "Moderate SLA Risk"
    }
  ];

  const handleApprovePlan = () => {
    setPlanApproved(true);
  };

  return (
    <div className="p-6 max-w-7xl mx-auto space-y-6">
      {/* Header */}
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4 border-b border-border pb-5">
        <div>
          <div className="flex items-center gap-2">
            <Building2 className="h-7 w-7 text-brand-primary" />
            <h1 className="text-2xl font-bold tracking-tight text-content-primary">
              Preventive Maintenance Planning & Fleet Optimization
            </h1>
          </div>
          <p className="text-small text-content-secondary mt-1">
            Organization-wide asset portfolio health, priority maintenance queue, location batching, and governed plan dispatch.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <span className="px-3 py-1 bg-emerald-500/10 text-emerald-400 rounded-full text-xs font-semibold border border-emerald-500/20 flex items-center gap-1">
            <CheckCircle2 className="h-3.5 w-3.5" /> 64 ASSETS MONITORED
          </span>
          <span className="px-3 py-1 bg-amber-500/10 text-amber-500 rounded-full text-xs font-semibold border border-amber-500/20 flex items-center gap-1">
            <AlertTriangle className="h-3.5 w-3.5" /> 3 QUEUED FOR PREVENTIVE ACTION
          </span>
        </div>
      </div>

      {/* Fleet Portfolio Metric Cards */}
      <div className="grid grid-cols-2 md:grid-cols-6 gap-3">
        <div className="bg-surface-elevated border border-border p-3 rounded-xl text-center">
          <div className="text-xs text-content-secondary font-medium">Total Assets</div>
          <div className="text-2xl font-bold text-content-primary mt-1">64</div>
          <div className="text-xs text-emerald-400 mt-0.5">Full Campus</div>
        </div>
        <div className="bg-surface-elevated border border-border p-3 rounded-xl text-center">
          <div className="text-xs text-content-secondary font-medium">Healthy</div>
          <div className="text-2xl font-bold text-emerald-400 mt-1">42</div>
          <div className="text-xs text-content-secondary mt-0.5">Normal Baseline</div>
        </div>
        <div className="bg-surface-elevated border border-border p-3 rounded-xl text-center">
          <div className="text-xs text-content-secondary font-medium">Monitored</div>
          <div className="text-2xl font-bold text-blue-400 mt-1">12</div>
          <div className="text-xs text-content-secondary mt-0.5">Active Telemetry</div>
        </div>
        <div className="bg-surface-elevated border border-border p-3 rounded-xl text-center">
          <div className="text-xs text-content-secondary font-medium">Degraded</div>
          <div className="text-2xl font-bold text-amber-400 mt-1">6</div>
          <div className="text-xs text-content-secondary mt-0.5">Minor Drift</div>
        </div>
        <div className="bg-surface-elevated border border-border p-3 rounded-xl text-center">
          <div className="text-xs text-content-secondary font-medium">At Risk</div>
          <div className="text-2xl font-bold text-amber-500 mt-1">3</div>
          <div className="text-xs text-amber-500 mt-0.5 font-medium">Preventive Due</div>
        </div>
        <div className="bg-surface-elevated border border-border p-3 rounded-xl text-center">
          <div className="text-xs text-content-secondary font-medium">Critical</div>
          <div className="text-2xl font-bold text-rose-500 mt-1">1</div>
          <div className="text-xs text-rose-500 mt-0.5 font-medium">Urgent Intervention</div>
        </div>
      </div>

      {/* Main Grid: Priority Queue & Strategy Optimizer */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">

        {/* Left 2 Columns: Prioritized Maintenance Queue & Location Batching */}
        <div className="lg:col-span-2 space-y-6">

          {/* Maintenance Priority Queue */}
          <div className="bg-surface-elevated border border-border rounded-xl p-6 space-y-4">
            <div className="flex items-center justify-between">
              <h3 className="text-base font-bold text-content-primary flex items-center gap-2">
                <ListFilter className="h-5 w-5 text-brand-primary" /> Prioritized Preventive Maintenance Queue
              </h3>
              <span className="text-xs text-content-secondary">
                Ranked by Risk Score, Recurrence & Overdue Days
              </span>
            </div>

            <div className="space-y-4">
              {priorityQueue.map((item) => (
                <div key={item.id} className="p-4 bg-surface rounded-lg border border-border/80 space-y-3">
                  <div className="flex flex-col md:flex-row justify-between md:items-center gap-2">
                    <div className="flex items-center gap-2">
                      <span className="px-2 py-0.5 bg-brand-primary/20 text-brand-primary text-xs font-bold rounded">
                        #{item.asset}
                      </span>
                      <span className="font-bold text-content-primary text-sm">{item.name}</span>
                    </div>
                    <div className="flex items-center gap-2">
                      <span className="text-xs font-semibold px-2 py-0.5 bg-amber-500/10 text-amber-500 rounded border border-amber-500/20">
                        RISK: {item.risk} (Score {item.score})
                      </span>
                      <span className="text-xs font-medium text-rose-400">
                        {item.overdue}
                      </span>
                    </div>
                  </div>

                  <div className="text-xs font-semibold text-brand-primary flex items-center gap-1.5">
                    <Wrench className="h-4 w-4" /> Recommended Action: {item.action}
                  </div>

                  <div className="border-t border-border pt-2 grid grid-cols-1 md:grid-cols-2 gap-2 text-xs">
                    <div>
                      <span className="text-content-secondary font-medium">Team & Skill:</span>{" "}
                      <span className="text-content-primary">{item.team} ({item.skill})</span>
                    </div>
                    <div>
                      <span className="text-content-secondary font-medium">Est. Duration:</span>{" "}
                      <span className="text-content-primary">{item.effort}</span>
                    </div>
                  </div>

                  <div className="bg-surface-elevated p-2.5 rounded border border-border/50 text-xs space-y-1">
                    <div className="font-semibold text-content-secondary">CONTRIBUTING EVIDENCE:</div>
                    {item.evidence.map((ev, idx) => (
                      <div key={idx} className="flex items-center gap-1.5 text-content-primary">
                        <span className="h-1 w-1 rounded-full bg-amber-500" /> {ev}
                      </div>
                    ))}
                  </div>
                </div>
              ))}
            </div>
          </div>

          {/* Location Batching Opportunity */}
          <div className="bg-surface-elevated border border-emerald-500/30 rounded-xl p-6 space-y-4">
            <div className="flex items-center justify-between">
              <h3 className="text-base font-bold text-content-primary flex items-center gap-2">
                <MapPin className="h-5 w-5 text-emerald-400" /> Spatial Location Batching Opportunity
              </h3>
              <span className="text-xs font-bold text-emerald-400 px-2.5 py-0.5 bg-emerald-500/10 rounded-full border border-emerald-500/20">
                SAVES 2.0 LABOR HOURS
              </span>
            </div>

            <div className="p-4 bg-surface rounded-lg border border-border space-y-3 text-xs">
              <div className="flex justify-between items-center">
                <span className="font-bold text-content-primary text-sm">Block B HVAC Sector Batch</span>
                <span className="text-emerald-400 font-semibold">1 Combined Visit vs 3 Separate Visits</span>
              </div>
              <div className="text-content-secondary">
                Assets: AC-204, AC-205, Shared Drain Line B · Required Team: HVAC Maintenance
              </div>
              <div className="p-2.5 bg-emerald-500/5 rounded border border-emerald-500/20 text-emerald-300">
                Operational Disruption Impact: Combines 3 separate tenant disruptions into 1 single off-hours Saturday visit (08:00–10:30 AM).
              </div>
            </div>
          </div>
        </div>

        {/* Right Column: Strategy Optimizer & Governed Plan Approval */}
        <div className="space-y-6">

          {/* Planning Strategy Optimizer */}
          <div className="bg-surface-elevated border border-border rounded-xl p-6 space-y-4">
            <div className="flex items-center justify-between">
              <h3 className="text-base font-bold text-content-primary flex items-center gap-2">
                <Sliders className="h-5 w-5 text-purple-400" /> Planning Strategy Optimizer
              </h3>
            </div>

            <div className="space-y-2">
              {strategies.map((st) => (
                <button
                  key={st.id}
                  onClick={() => setSelectedStrategy(st.id)}
                  className={`w-full text-left p-3 rounded-lg border transition-all ${
                    selectedStrategy === st.id
                      ? "bg-brand-primary/10 border-brand-primary text-content-primary"
                      : "bg-surface border-border text-content-secondary hover:text-content-primary"
                  }`}
                >
                  <div className="font-bold text-xs flex justify-between">
                    <span>{st.name}</span>
                    <span className="text-purple-400">{st.laborHours} hours</span>
                  </div>
                  <div className="text-xs text-content-secondary mt-1">{st.desc}</div>
                </button>
              ))}
            </div>
          </div>

          {/* Governed Plan Approval Box */}
          <div className="bg-surface-elevated border border-brand-primary/30 rounded-xl p-6 space-y-4">
            <div className="flex items-center justify-between">
              <h3 className="text-base font-bold text-content-primary flex items-center gap-2">
                <Brain className="h-5 w-5 text-brand-primary" /> Governed Plan Review
              </h3>
              <span className={`text-xs font-bold px-2 py-0.5 rounded ${
                planApproved ? "bg-emerald-500/20 text-emerald-400" : "bg-amber-500/20 text-amber-400"
              }`}>
                {planApproved ? "STATUS: APPROVED" : "STATUS: PROPOSED"}
              </span>
            </div>

            <div className="p-3 bg-surface rounded border border-border space-y-2 text-xs">
              <div className="font-semibold text-content-primary">
                Canonical Maintenance Plan (Next 7 Days)
              </div>
              <div className="text-content-secondary">
                Strategy: <span className="font-bold text-brand-primary">{selectedStrategy}</span>
              </div>
              <div className="text-content-secondary">
                Window: Saturday 08:00–12:00 (POL-201 Compliant)
              </div>
            </div>

            {planApproved ? (
              <div className="p-3 bg-emerald-500/10 border border-emerald-500/20 rounded-lg text-xs text-emerald-400 flex items-center gap-2 font-medium">
                <CheckCircle2 className="h-4 w-4" /> Plan Approved! Multi-Team Work Package & Tasks Dispatched to Orchestration Engine.
              </div>
            ) : (
              <div className="flex gap-2">
                <button
                  onClick={handleApprovePlan}
                  className="flex-1 py-2.5 bg-brand-primary text-white text-xs font-semibold rounded-lg hover:bg-brand-primary/90 transition-colors flex items-center justify-center gap-1.5"
                >
                  <FileCheck className="h-4 w-4" /> Approve Plan
                </button>
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
