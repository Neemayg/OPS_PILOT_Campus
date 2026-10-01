"use client";

import React from "react";
import { useParams } from "next/navigation";
import { 
  GitMerge, 
  MessageSquare, 
  Mail, 
  Activity, 
  Smartphone, 
  Terminal, 
  Layers, 
  ShieldCheck, 
  Clock, 
  MapPin, 
  AlertTriangle,
  Lightbulb,
  ArrowRight,
  CheckCircle2
} from "lucide-react";

export default function IncidentFusionPage() {
  const params = useParams();
  const incidentId = (params?.id as string) || "OP-112484";

  return (
    <div className="p-6 max-w-7xl mx-auto space-y-6">
      {/* Header */}
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4 border-b border-border pb-5">
        <div>
          <div className="flex items-center gap-2">
            <GitMerge className="h-7 w-7 text-brand-primary animate-pulse" />
            <h1 className="text-2xl font-bold tracking-tight text-content-primary">
              Multi-Source Incident Fusion & Correlation
            </h1>
          </div>
          <p className="text-small text-content-secondary mt-1">
            Canonical unified operational view aggregating cross-channel signals into a single governed incident.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <span className="px-3 py-1 bg-emerald-500/10 text-emerald-500 rounded-full text-xs font-semibold border border-emerald-500/20">
            AUTO-FUSED (Confidence 93%)
          </span>
          <span className="px-3 py-1 bg-rose-500/10 text-rose-500 rounded-full text-xs font-semibold border border-rose-500/20">
            P1 HIGH PRIORITY
          </span>
        </div>
      </div>

      {/* Grid Layout */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        {/* Main Column */}
        <div className="lg:col-span-2 space-y-6">
          {/* Primary Incident Card */}
          <div className="bg-surface-elevated border border-border rounded-xl p-6 space-y-4 shadow-sm">
            <div className="flex items-center justify-between">
              <span className="text-xs font-mono text-content-secondary font-semibold">
                INCIDENT {incidentId}
              </span>
              <span className="text-xs bg-surface px-2.5 py-1 rounded font-medium text-content-secondary">
                Location: LOC-ROOM-204 · Asset: AST-HVAC-204
              </span>
            </div>
            <h2 className="text-xl font-bold text-content-primary">
              Block B Room 204 HVAC Water Leakage & Flooding Risk
            </h2>
            <p className="text-small text-content-secondary">
              Canonical operational incident fused from 3 independent signals across WhatsApp, Email, and IoT Telemetry within an 11-minute observation window.
            </p>

            <div className="grid grid-cols-3 gap-3 pt-2">
              <div className="bg-surface p-3 rounded-lg border border-border/50">
                <div className="text-xs text-content-secondary">Source Channels</div>
                <div className="text-small font-bold text-content-primary mt-1">3 Channels (WA, Email, IoT)</div>
              </div>
              <div className="bg-surface p-3 rounded-lg border border-border/50">
                <div className="text-xs text-content-secondary">Duplicate Reduction</div>
                <div className="text-small font-bold text-emerald-500 mt-1">-66% Triage Workload</div>
              </div>
              <div className="bg-surface p-3 rounded-lg border border-border/50">
                <div className="text-xs text-content-secondary">Governance Status</div>
                <div className="text-small font-bold text-brand-primary mt-1">Policy Permitted (POL-201)</div>
              </div>
            </div>
          </div>

          {/* Source Signals Breakdown (Never Destroyed) */}
          <div className="bg-surface-elevated border border-border rounded-xl p-6 space-y-4">
            <h3 className="text-base font-bold text-content-primary flex items-center gap-2">
              <Layers className="h-5 w-5 text-brand-primary" /> Source Signal Provenance (3 Correlated Signals)
            </h3>

            <div className="space-y-3">
              {/* WhatsApp Signal */}
              <div className="p-4 bg-surface rounded-lg border border-border/50 space-y-2">
                <div className="flex items-center justify-between text-xs">
                  <span className="inline-flex items-center gap-1 font-semibold text-emerald-500">
                    <MessageSquare className="h-3.5 w-3.5" /> WhatsApp Business Webhook
                  </span>
                  <span className="text-content-secondary">10:04 AM · Sender: +91 9876543210</span>
                </div>
                <div className="text-small font-medium text-content-primary">
                  &quot;Block B room 204 AC leaking water heavily.&quot;
                </div>
                <div className="text-xs text-content-secondary italic">
                  Normalized: AC water leakage in Room 204
                </div>
              </div>

              {/* IoT Telemetry Signal */}
              <div className="p-4 bg-surface rounded-lg border border-border/50 space-y-2">
                <div className="flex items-center justify-between text-xs">
                  <span className="inline-flex items-center gap-1 font-semibold text-blue-400">
                    <Activity className="h-3.5 w-3.5" /> IoT Telemetry Alert (#HUM-204)
                  </span>
                  <span className="text-content-secondary">10:07 AM · Sensor: HUM-204</span>
                </div>
                <div className="text-small font-medium text-content-primary">
                  &quot;Humidity spike detected in Block B / Room 204 (+45% in 10m).&quot;
                </div>
                <div className="text-xs text-content-secondary italic">
                  Normalized: Humidity anomaly spike (+45%)
                </div>
              </div>

              {/* Email Signal */}
              <div className="p-4 bg-surface rounded-lg border border-border/50 space-y-2">
                <div className="flex items-center justify-between text-xs">
                  <span className="inline-flex items-center gap-1 font-semibold text-purple-400">
                    <Mail className="h-3.5 w-3.5" /> Email Intake
                  </span>
                  <span className="text-content-secondary">10:09 AM · Sender: facilities@campus.edu</span>
                </div>
                <div className="text-small font-medium text-content-primary">
                  &quot;Water leaking near AC-204 in room 204.&quot;
                </div>
                <div className="text-xs text-content-secondary italic">
                  Normalized: AC-204 water leakage report
                </div>
              </div>
            </div>
          </div>

          {/* Correlation Provenance Timeline */}
          <div className="bg-surface-elevated border border-border rounded-xl p-6 space-y-4">
            <h3 className="text-base font-bold text-content-primary flex items-center gap-2">
              <Clock className="h-5 w-5 text-brand-primary" /> Multi-Signal Correlation Timeline
            </h3>

            <div className="relative border-l-2 border-border ml-4 pl-6 space-y-5">
              <div className="relative">
                <div className="absolute -left-[31px] top-0.5 bg-surface border-2 border-emerald-500 rounded-full h-5 w-5"></div>
                <div className="text-xs font-semibold text-content-secondary">10:04 AM</div>
                <div className="text-small font-medium text-content-primary">WhatsApp signal received</div>
              </div>
              <div className="relative">
                <div className="absolute -left-[31px] top-0.5 bg-surface border-2 border-blue-500 rounded-full h-5 w-5"></div>
                <div className="text-xs font-semibold text-content-secondary">10:07 AM</div>
                <div className="text-small font-medium text-content-primary">IoT Telemetry humidity spike alert received</div>
              </div>
              <div className="relative">
                <div className="absolute -left-[31px] top-0.5 bg-surface border-2 border-purple-500 rounded-full h-5 w-5"></div>
                <div className="text-xs font-semibold text-content-secondary">10:09 AM</div>
                <div className="text-small font-medium text-content-primary">Email report received</div>
              </div>
              <div className="relative">
                <div className="absolute -left-[31px] top-0.5 bg-brand-primary rounded-full h-5 w-5"></div>
                <div className="text-xs font-semibold text-brand-primary">10:10 AM</div>
                <div className="text-small font-medium text-content-primary">Correlation Engine evaluated score 0.93 across 3 signals</div>
              </div>
              <div className="relative">
                <div className="absolute -left-[31px] top-0.5 bg-emerald-500 rounded-full h-5 w-5"></div>
                <div className="text-xs font-semibold text-emerald-500">10:11 AM</div>
                <div className="text-small font-medium text-content-primary">Auto-Fused into Incident OP-112484</div>
              </div>
            </div>
          </div>
        </div>

        {/* Sidebar: Correlation Reasoning & Root-Cause Hypothesis */}
        <div className="space-y-6">
          {/* Correlation Score Card */}
          <div className="bg-surface-elevated border border-border rounded-xl p-5 space-y-4">
            <h3 className="text-base font-bold text-content-primary">Correlation Factors</h3>

            <div className="space-y-3 text-small">
              <div>
                <div className="flex justify-between font-medium">
                  <span className="text-content-secondary">Asset Match (35%)</span>
                  <span className="text-emerald-500 font-bold">1.0 / 1.0</span>
                </div>
                <div className="w-full bg-surface h-2 rounded-full mt-1 overflow-hidden">
                  <div className="bg-emerald-500 h-full w-full"></div>
                </div>
              </div>

              <div>
                <div className="flex justify-between font-medium">
                  <span className="text-content-secondary">Location Match (25%)</span>
                  <span className="text-emerald-500 font-bold">1.0 / 1.0</span>
                </div>
                <div className="w-full bg-surface h-2 rounded-full mt-1 overflow-hidden">
                  <div className="bg-emerald-500 h-full w-full"></div>
                </div>
              </div>

              <div>
                <div className="flex justify-between font-medium">
                  <span className="text-content-secondary">Time Proximity (20%)</span>
                  <span className="text-emerald-500 font-bold">1.0 / 1.0</span>
                </div>
                <div className="w-full bg-surface h-2 rounded-full mt-1 overflow-hidden">
                  <div className="bg-emerald-500 h-full w-full"></div>
                </div>
              </div>

              <div>
                <div className="flex justify-between font-medium">
                  <span className="text-content-secondary">Semantic Match (20%)</span>
                  <span className="text-emerald-500 font-bold">0.9 / 1.0</span>
                </div>
                <div className="w-full bg-surface h-2 rounded-full mt-1 overflow-hidden">
                  <div className="bg-emerald-500 h-full style={{width: '90%'}}"></div>
                </div>
              </div>
            </div>

            <div className="border-t border-border pt-3">
              <div className="text-xs text-content-secondary">Overall Correlation Confidence</div>
              <div className="text-2xl font-bold text-emerald-500 mt-1">93.0%</div>
            </div>
          </div>

          {/* Root Cause Hypothesis Card */}
          <div className="bg-surface-elevated border border-border rounded-xl p-5 space-y-3">
            <div className="flex items-center gap-2 text-amber-500">
              <Lightbulb className="h-5 w-5" />
              <h3 className="text-base font-bold text-content-primary">Root-Cause Hypothesis</h3>
            </div>

            <div className="bg-amber-500/10 border border-amber-500/20 rounded-lg p-3 text-small text-amber-200">
              Shared HVAC Condensate Drain Blockage in Block B (Confidence 88%)
            </div>

            <p className="text-xs text-content-secondary leading-relaxed">
              Multiple independent user reports and IoT humidity telemetry in Room 204 & 205 share a single physical condensate line.
            </p>

            <div className="text-xs space-y-1 text-content-secondary font-mono pt-1">
              <div>• IoT Sensor #HUM-204 humidity spike (+45%)</div>
              <div>• WhatsApp user report</div>
              <div>• Email facility report</div>
            </div>

            <div className="pt-2">
              <span className="text-xs font-semibold text-amber-400 bg-amber-500/10 px-2.5 py-1 rounded inline-block">
                Requires Independent Technician Verification
              </span>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
