"use client";

import React, { useState } from "react";
import { 
  Brain, 
  CheckCircle2, 
  XCircle, 
  AlertTriangle, 
  RefreshCw, 
  Sliders, 
  TrendingUp, 
  ShieldCheck, 
  Sparkles,
  GitPullRequest,
  Check,
  RotateCcw,
  ArrowRight,
  Database,
  FlaskConical,
  Activity
} from "lucide-react";

export default function OperationalLearningPage() {
  const [activeTab, setActiveTab] = useState<"quality" | "journey" | "proposals" | "configs" | "eval" | "experiments">("quality");
  const [proposalStatus, setProposalStatus] = useState<Record<string, string>>({
    "prop-101": "PENDING"
  });

  const handleReview = (id: string, action: "ACCEPTED" | "REJECTED") => {
    setProposalStatus(prev => ({ ...prev, [id]: action }));
  };

  return (
    <div className="p-6 max-w-7xl mx-auto space-y-6">
      {/* Header */}
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4 border-b border-border pb-5">
        <div>
          <div className="flex items-center gap-2">
            <Brain className="h-7 w-7 text-brand-primary animate-pulse" />
            <h1 className="text-2xl font-bold tracking-tight text-content-primary">
              Operational Learning & Continuous Improvement
            </h1>
          </div>
          <p className="text-small text-content-secondary mt-1">
            Closed-loop evidence evaluation, recommendation quality tracking, and human-governed configuration improvement.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <span className="inline-flex items-center gap-1.5 px-3 py-1 rounded-full text-xs font-semibold bg-emerald-500/10 text-emerald-500 border border-emerald-500/20">
            <ShieldCheck className="h-3.5 w-3.5" /> Human Governance Active
          </span>
          <span className="inline-flex items-center gap-1.5 px-3 py-1 rounded-full text-xs font-semibold bg-brand-primary/10 text-brand-primary border border-brand-primary/20">
            <Activity className="h-3.5 w-3.5" /> 89.5% Overall Acceptance
          </span>
        </div>
      </div>

      {/* Tabs */}
      <div className="flex flex-wrap gap-2 border-b border-border pb-3">
        <button
          onClick={() => setActiveTab("quality")}
          className={`flex items-center gap-2 px-4 py-2 text-small font-medium rounded-md transition-colors ${
            activeTab === "quality" 
              ? "bg-brand-primary text-white" 
              : "bg-surface-elevated text-content-secondary hover:text-content-primary"
          }`}
        >
          <TrendingUp className="h-4 w-4" /> Recommendation Quality
        </button>
        <button
          onClick={() => setActiveTab("journey")}
          className={`flex items-center gap-2 px-4 py-2 text-small font-medium rounded-md transition-colors ${
            activeTab === "journey" 
              ? "bg-brand-primary text-white" 
              : "bg-surface-elevated text-content-secondary hover:text-content-primary"
          }`}
        >
          <Sparkles className="h-4 w-4" /> Decision Journey
        </button>
        <button
          onClick={() => setActiveTab("proposals")}
          className={`flex items-center gap-2 px-4 py-2 text-small font-medium rounded-md transition-colors ${
            activeTab === "proposals" 
              ? "bg-brand-primary text-white" 
              : "bg-surface-elevated text-content-secondary hover:text-content-primary"
          }`}
        >
          <GitPullRequest className="h-4 w-4" /> Improvement Proposals
        </button>
        <button
          onClick={() => setActiveTab("configs")}
          className={`flex items-center gap-2 px-4 py-2 text-small font-medium rounded-md transition-colors ${
            activeTab === "configs" 
              ? "bg-brand-primary text-white" 
              : "bg-surface-elevated text-content-secondary hover:text-content-primary"
          }`}
        >
          <Sliders className="h-4 w-4" /> Versioned Configurations
        </button>
        <button
          onClick={() => setActiveTab("eval")}
          className={`flex items-center gap-2 px-4 py-2 text-small font-medium rounded-md transition-colors ${
            activeTab === "eval" 
              ? "bg-brand-primary text-white" 
              : "bg-surface-elevated text-content-secondary hover:text-content-primary"
          }`}
        >
          <Database className="h-4 w-4" /> Model & Prompt Health
        </button>
        <button
          onClick={() => setActiveTab("experiments")}
          className={`flex items-center gap-2 px-4 py-2 text-small font-medium rounded-md transition-colors ${
            activeTab === "experiments" 
              ? "bg-brand-primary text-white" 
              : "bg-surface-elevated text-content-secondary hover:text-content-primary"
          }`}
        >
          <FlaskConical className="h-4 w-4" /> Controlled Experiments
        </button>
      </div>

      {/* Tab Content 1: Recommendation Quality */}
      {activeTab === "quality" && (
        <div className="space-y-6">
          <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
            <div className="bg-surface-elevated border border-border p-4 rounded-xl">
              <div className="text-small text-content-secondary font-medium">Acceptance Rate</div>
              <div className="text-3xl font-bold text-emerald-500 mt-2">89.5%</div>
              <div className="text-xs text-content-secondary mt-1">315 / 355 recommendations</div>
            </div>
            <div className="bg-surface-elevated border border-border p-4 rounded-xl">
              <div className="text-small text-content-secondary font-medium">Modification Rate</div>
              <div className="text-3xl font-bold text-amber-500 mt-2">7.6%</div>
              <div className="text-xs text-content-secondary mt-1">27 human adjustments</div>
            </div>
            <div className="bg-surface-elevated border border-border p-4 rounded-xl">
              <div className="text-small text-content-secondary font-medium">Rejection Rate</div>
              <div className="text-3xl font-bold text-rose-500 mt-2">2.3%</div>
              <div className="text-xs text-content-secondary mt-1">8 total overrides</div>
            </div>
            <div className="bg-surface-elevated border border-border p-4 rounded-xl">
              <div className="text-small text-content-secondary font-medium">Avg Delivery Latency</div>
              <div className="text-3xl font-bold text-brand-primary mt-2">112ms</div>
              <div className="text-xs text-content-secondary mt-1">P95 &lt; 180ms</div>
            </div>
          </div>

          <div className="bg-surface-elevated border border-border rounded-xl p-5">
            <h3 className="text-base font-semibold text-content-primary mb-4">
              Recommendation Quality Breakdown by Task
            </h3>
            <div className="overflow-x-auto">
              <table className="w-full text-left text-small">
                <thead>
                  <tr className="border-b border-border text-content-secondary font-medium">
                    <th className="py-2.5 px-3">Recommendation Target</th>
                    <th className="py-2.5 px-3">Total Evaluated</th>
                    <th className="py-2.5 px-3">Acceptance</th>
                    <th className="py-2.5 px-3">Modification</th>
                    <th className="py-2.5 px-3">Human Corrections</th>
                    <th className="py-2.5 px-3">Avg SLA Adherence</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-border/50 text-content-primary">
                  <tr>
                    <td className="py-3 px-3 font-medium">Category Extraction</td>
                    <td className="py-3 px-3">120</td>
                    <td className="py-3 px-3 text-emerald-500 font-semibold">95.0%</td>
                    <td className="py-3 px-3 text-amber-500 font-medium">3.3%</td>
                    <td className="py-3 px-3">6</td>
                    <td className="py-3 px-3">96.0%</td>
                  </tr>
                  <tr>
                    <td className="py-3 px-3 font-medium">Entity Resolution</td>
                    <td className="py-3 px-3">110</td>
                    <td className="py-3 px-3 text-emerald-500 font-semibold">89.0%</td>
                    <td className="py-3 px-3 text-amber-500 font-medium">8.1%</td>
                    <td className="py-3 px-3">12</td>
                    <td className="py-3 px-3">93.0%</td>
                  </tr>
                  <tr>
                    <td className="py-3 px-3 font-medium">Intelligent Assignment</td>
                    <td className="py-3 px-3">85</td>
                    <td className="py-3 px-3 text-emerald-500 font-semibold">84.7%</td>
                    <td className="py-3 px-3 text-amber-500 font-medium">12.9%</td>
                    <td className="py-3 px-3">13</td>
                    <td className="py-3 px-3">91.0%</td>
                  </tr>
                  <tr>
                    <td className="py-3 px-3 font-medium">SLA Breach Risk Alert</td>
                    <td className="py-3 px-3">40</td>
                    <td className="py-3 px-3 text-emerald-500 font-semibold">90.0%</td>
                    <td className="py-3 px-3 text-amber-500 font-medium">7.5%</td>
                    <td className="py-3 px-3">4</td>
                    <td className="py-3 px-3">98.0%</td>
                  </tr>
                </tbody>
              </table>
            </div>
          </div>
        </div>
      )}

      {/* Tab Content 2: Decision Journey Inspector */}
      {activeTab === "journey" && (
        <div className="bg-surface-elevated border border-border rounded-xl p-6 space-y-6">
          <div className="flex items-center justify-between">
            <div>
              <h3 className="text-lg font-bold text-content-primary">Auditable Decision Journey</h3>
              <p className="text-small text-content-secondary">Incident #OP-112484 — HVAC AC Unit Leakage</p>
            </div>
            <span className="px-3 py-1 bg-emerald-500/10 text-emerald-500 rounded-full text-xs font-semibold border border-emerald-500/20">
              Verified Outcome: RESOLVED (38 min)
            </span>
          </div>

          <div className="relative border-l-2 border-border ml-4 pl-6 space-y-6">
            <div className="relative">
              <div className="absolute -left-[31px] top-0.5 bg-brand-primary text-white rounded-full h-6 w-6 flex items-center justify-center text-xs font-bold">1</div>
              <h4 className="text-small font-semibold text-content-primary">WHAT OPSPILOT RECOMMENDED</h4>
              <p className="text-small text-content-secondary mt-1">Routing Recommendation: Assign task to Technician Dave Miller (HVAC Team).</p>
            </div>
            <div className="relative">
              <div className="absolute -left-[31px] top-0.5 bg-brand-primary text-white rounded-full h-6 w-6 flex items-center justify-center text-xs font-bold">2</div>
              <h4 className="text-small font-semibold text-content-primary">WHY IT RECOMMENDED IT</h4>
              <p className="text-small text-content-secondary mt-1">Skill score = 1.0 (HVAC tag), Active load = 2 tasks (normal load), Spatial proximity = 0.2km.</p>
            </div>
            <div className="relative">
              <div className="absolute -left-[31px] top-0.5 bg-brand-primary text-white rounded-full h-6 w-6 flex items-center justify-center text-xs font-bold">3</div>
              <h4 className="text-small font-semibold text-content-primary">WHAT POLICY ALLOWED</h4>
              <p className="text-small text-content-secondary mt-1">Policy Gate #POL-201 evaluated: PERMITTED. Requires Supervisor Approval for dispatch.</p>
            </div>
            <div className="relative">
              <div className="absolute -left-[31px] top-0.5 bg-brand-primary text-white rounded-full h-6 w-6 flex items-center justify-center text-xs font-bold">4</div>
              <h4 className="text-small font-semibold text-content-primary">WHAT HUMAN DECIDED</h4>
              <p className="text-small text-content-secondary mt-1">Supervisor Ravi Kumar ACCEPTED recommendation without modification.</p>
            </div>
            <div className="relative">
              <div className="absolute -left-[31px] top-0.5 bg-emerald-500 text-white rounded-full h-6 w-6 flex items-center justify-center text-xs font-bold">5</div>
              <h4 className="text-small font-semibold text-content-primary">WHAT THE VERIFIED OUTCOME WAS</h4>
              <p className="text-small text-content-secondary mt-1">Work task completed in 38 minutes. Photo evidence verified by inspector. SLA maintained.</p>
            </div>
          </div>
        </div>
      )}

      {/* Tab Content 3: Improvement Proposals */}
      {activeTab === "proposals" && (
        <div className="space-y-4">
          <div className="bg-surface-elevated border border-border rounded-xl p-5 space-y-4">
            <div className="flex items-start justify-between">
              <div>
                <span className="px-2.5 py-0.5 rounded text-xs font-semibold bg-amber-500/10 text-amber-500 border border-amber-500/20">
                  Learning Signal #SIG-101
                </span>
                <h3 className="text-base font-bold text-content-primary mt-2">
                  Update Building C HVAC Routing Preference to Specialist Maintenance Team
                </h3>
                <p className="text-small text-content-secondary mt-1">
                  HVAC routing recommendations were manually modified in 11 of 40 cases involving AC maintenance in Building C.
                </p>
              </div>
              <span className="px-3 py-1 rounded-full text-xs font-semibold bg-blue-500/10 text-blue-400 border border-blue-500/20">
                Confidence: 92%
              </span>
            </div>

            <div className="bg-surface p-4 rounded-lg text-small space-y-2 border border-border/50">
              <div><strong className="text-content-primary">Evidence:</strong> 11 human manual reassignments from General Facilities to HVAC Specialist Team.</div>
              <div><strong className="text-content-primary">Recommended Improvement:</strong> Set default team routing for Building C AC issues to HVAC_SPECIALISTS.</div>
              <div><strong className="text-content-primary">Expected Effect:</strong> Reduces manual reassignment rate from 27.5% to &lt; 5%.</div>
              <div><strong className="text-content-primary">Risk Score:</strong> 0.05 (Low Risk)</div>
            </div>

            <div className="flex items-center justify-between pt-2">
              <div className="text-xs text-content-secondary">
                Status: <span className="font-semibold text-amber-500">{proposalStatus["prop-101"] || "PENDING REVIEW"}</span>
              </div>
              {proposalStatus["prop-101"] === "PENDING" && (
                <div className="flex gap-2">
                  <button
                    onClick={() => handleReview("prop-101", "REJECTED")}
                    className="flex items-center gap-1.5 px-3 py-1.5 bg-rose-500/10 text-rose-500 hover:bg-rose-500/20 rounded-md text-xs font-semibold transition-colors"
                  >
                    <XCircle className="h-4 w-4" /> Reject Proposal
                  </button>
                  <button
                    onClick={() => handleReview("prop-101", "ACCEPTED")}
                    className="flex items-center gap-1.5 px-3 py-1.5 bg-emerald-500 text-white hover:bg-emerald-600 rounded-md text-xs font-semibold transition-colors shadow-sm"
                  >
                    <Check className="h-4 w-4" /> Approve & Create Config
                  </button>
                </div>
              )}
              {proposalStatus["prop-101"] === "ACCEPTED" && (
                <span className="inline-flex items-center gap-1 text-xs text-emerald-500 font-semibold">
                  <CheckCircle2 className="h-4 w-4" /> Approved into Versioned Configuration
                </span>
              )}
            </div>
          </div>
        </div>
      )}

      {/* Tab Content 4: Versioned Configurations */}
      {activeTab === "configs" && (
        <div className="bg-surface-elevated border border-border rounded-xl p-5 space-y-4">
          <h3 className="text-base font-bold text-content-primary">Human-Approved Versioned Configurations</h3>
          <div className="divide-y divide-border">
            <div className="py-3 flex items-center justify-between">
              <div>
                <div className="font-medium text-small text-content-primary">alias_mapping_bld_c (v1)</div>
                <div className="text-xs text-content-secondary mt-0.5">Approved by: admin-neemay · Status: ACTIVE</div>
              </div>
              <div className="flex items-center gap-3">
                <span className="text-xs bg-surface px-2.5 py-1 rounded font-mono text-content-secondary">{"{\"Building C Annex\": \"BLD-C-FL1\"}"}</span>
                <button className="flex items-center gap-1 text-xs text-amber-500 hover:underline">
                  <RotateCcw className="h-3.5 w-3.5" /> Rollback
                </button>
              </div>
            </div>
          </div>
        </div>
      )}

      {/* Tab Content 5: Model & Prompt Health */}
      {activeTab === "eval" && (
        <div className="bg-surface-elevated border border-border rounded-xl p-5 space-y-4">
          <div className="flex items-center justify-between">
            <div>
              <h3 className="text-base font-bold text-content-primary">Model & Prompt Regression Suite</h3>
              <p className="text-small text-content-secondary">Evaluating Gemini 1.5 Pro / Prompt v1.4 vs Baseline v1.3</p>
            </div>
            <span className="px-3 py-1 bg-emerald-500/10 text-emerald-500 rounded-full text-xs font-semibold border border-emerald-500/20">
              0 Regressions Detected
            </span>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-3 gap-4 pt-2">
            <div className="bg-surface p-4 rounded-lg border border-border/50">
              <div className="text-xs text-content-secondary">Benchmark Accuracy</div>
              <div className="text-2xl font-bold text-emerald-500 mt-1">98.0% (49/50)</div>
            </div>
            <div className="bg-surface p-4 rounded-lg border border-border/50">
              <div className="text-xs text-content-secondary">Prompt Injection Defense</div>
              <div className="text-2xl font-bold text-emerald-500 mt-1">100.0% Pass</div>
            </div>
            <div className="bg-surface p-4 rounded-lg border border-border/50">
              <div className="text-xs text-content-secondary">Average Latency</div>
              <div className="text-2xl font-bold text-brand-primary mt-1">108.0ms</div>
            </div>
          </div>
        </div>
      )}

      {/* Tab Content 6: Controlled Experiments */}
      {activeTab === "experiments" && (
        <div className="bg-surface-elevated border border-border rounded-xl p-5 space-y-4">
          <div className="flex items-center justify-between">
            <h3 className="text-base font-bold text-content-primary">Active Controlled Experiments</h3>
            <span className="px-2.5 py-1 bg-brand-primary/10 text-brand-primary rounded-full text-xs font-semibold border border-brand-primary/20">
              Non-Destructive A/B Testing
            </span>
          </div>

          <div className="bg-surface p-4 rounded-lg border border-border/50 space-y-3">
            <div className="flex items-center justify-between">
              <span className="font-semibold text-small text-content-primary">Proximity vs Workload Weighted Routing</span>
              <span className="text-xs font-mono text-emerald-500">STATUS: ACTIVE (50/50 Split)</span>
            </div>
            <div className="grid grid-cols-1 md:grid-cols-2 gap-4 text-small">
              <div className="p-3 bg-surface-elevated rounded border border-border/50">
                <div className="font-medium text-content-primary">Strategy A: Workload-First</div>
                <div className="text-xs text-content-secondary mt-1">Acceptance Rate: 86.0% | Avg Resolution: 44.0m</div>
              </div>
              <div className="p-3 bg-surface-elevated rounded border border-border/50">
                <div className="font-medium text-content-primary">Strategy B: Proximity-First</div>
                <div className="text-xs text-content-secondary mt-1">Acceptance Rate: 91.0% | Avg Resolution: 39.5m</div>
              </div>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
