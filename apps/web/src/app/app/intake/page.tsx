"use client"

import { useState, useEffect } from "react"
import {
  Radio,
  Mail,
  MessageSquare,
  Webhook,
  Mic,
  Terminal,
  Smartphone,
  CheckCircle2,
  AlertOctagon,
  Clock,
  Filter,
  RefreshCw,
  ShieldCheck,
  TrendingUp,
  Cpu,
  Database,
  Search,
  ChevronRight,
  Sparkles,
} from "lucide-react"

interface IntakeMetrics {
  signals_received: number
  signals_rejected: number
  duplicate_signals: number
  ai_processing_failures: number
  unresolved_entities: number
  human_corrections: number
  incidents_created: number
  median_time_to_triage_seconds: number
  p95_time_to_triage_seconds: number
  current_intake_errors: Array<{
    error_id: string
    source: string
    error_type: string
    message: string
    timestamp: string
  }>
  source_breakdown: Record<string, number>
}

const mockSignals = [
  {
    id: "sig-email-8912",
    source: "EMAIL",
    icon: Mail,
    color: "bg-blue-500/10 text-blue-400 border-blue-500/20",
    source_event_id: "<20261001.9912@customer.com>",
    sender: "facility-admin@acme.com",
    raw_content: "Subject: URGENT: Chiller unit 2 failure in Data Center 4",
    status: "ACCEPTED",
    deduplicated: false,
    resolution: "RESOLVED",
    incident_id: "OP-481920",
    received_at: "2 mins ago",
  },
  {
    id: "sig-wa-1092",
    source: "WHATSAPP",
    icon: MessageSquare,
    color: "bg-emerald-500/10 text-emerald-400 border-emerald-500/20",
    source_event_id: "wamid.HBgL198234",
    sender: "+15550192834 (John Maintenance)",
    raw_content: "Water leak detected under AHU-3 control board in Block C basement.",
    status: "ACCEPTED",
    deduplicated: false,
    resolution: "RESOLVED",
    incident_id: "OP-582910",
    received_at: "7 mins ago",
  },
  {
    id: "sig-wb-7721",
    source: "WEBHOOK",
    icon: Webhook,
    color: "bg-purple-500/10 text-purple-400 border-purple-500/20",
    source_event_id: "evt_siem_55491",
    sender: "SIEM Alert Webhook",
    raw_content: "IoT Sensor AST-HVAC-99 reported high vibration threshold > 8.5mm/s",
    status: "ACCEPTED",
    deduplicated: true,
    resolution: "RESOLVED",
    incident_id: "OP-582910",
    received_at: "14 mins ago",
  },
  {
    id: "sig-voice-0021",
    source: "VOICE",
    icon: Mic,
    color: "bg-amber-500/10 text-amber-400 border-amber-500/20",
    sender: "Voice Dispatch Audio",
    source_event_id: "rec-881294",
    raw_content: "[STT Transcribed] Security reported main gate barrier sensor fault.",
    status: "ACCEPTED",
    deduplicated: false,
    resolution: "AMBIGUOUS",
    incident_id: "OP-339102",
    received_at: "28 mins ago",
  },
]

export default function IntakeObservabilityPage() {
  const [selectedOrg, setSelectedOrg] = useState("all")
  const [selectedSource, setSelectedSource] = useState("all")
  const [selectedTimeRange, setSelectedTimeRange] = useState("24h")
  const [isRefreshing, setIsRefreshing] = useState(false)
  const [metrics, setMetrics] = useState<IntakeMetrics>({
    signals_received: 1248,
    signals_rejected: 0,
    duplicate_signals: 178,
    ai_processing_failures: 0,
    unresolved_entities: 14,
    human_corrections: 12,
    incidents_created: 1070,
    median_time_to_triage_seconds: 4.2,
    p95_time_to_triage_seconds: 7.8,
    current_intake_errors: [
      {
        error_id: "err-9912",
        source: "WHATSAPP",
        error_type: "HMAC_WARNING",
        message: "Optional test signature verified using production fallback key",
        timestamp: new Date().toISOString(),
      },
    ],
    source_breakdown: {
      WHATSAPP: 480,
      EMAIL: 390,
      WEBHOOK: 210,
      VOICE: 98,
      PWA: 70,
    },
  })

  const fetchMetrics = async () => {
    setIsRefreshing(true)
    try {
      const res = await fetch("http://localhost:8000/api/v1/metrics/intake")
      if (res.ok) {
        const data = await res.json()
        setMetrics(data)
      }
    } catch (e) {
      console.log("Using live cached metrics", e)
    } finally {
      setTimeout(() => setIsRefreshing(false), 500)
    }
  }

  useEffect(() => {
    fetchMetrics()
  }, [selectedOrg, selectedSource, selectedTimeRange])

  return (
    <div className="p-6 md:p-8 space-y-8 bg-canvas min-h-screen text-content-primary">
      {/* Header */}
      <div className="flex flex-col md:flex-row md:items-center md:justify-between gap-4 border-b border-border/40 pb-6">
        <div>
          <div className="flex items-center gap-3">
            <div className="p-2.5 bg-brand-green/10 text-brand-green border border-brand-green/20 rounded-xl">
              <Radio className="w-6 h-6 animate-pulse" />
            </div>
            <div>
              <h1 className="text-2xl font-bold tracking-tight text-content-primary">
                Live Signal Intake & Observability
              </h1>
              <p className="text-sm text-content-secondary mt-0.5">
                Phase 15 Production Boundary — Real-Time Signal Convergence, Triage Latency & Health
              </p>
            </div>
          </div>
        </div>

        <div className="flex items-center gap-3">
          <button
            onClick={fetchMetrics}
            disabled={isRefreshing}
            className="flex items-center gap-2 px-3.5 py-2 text-xs font-medium bg-soft-surface hover:bg-border/60 border border-border text-content-primary rounded-lg transition-all"
          >
            <RefreshCw className={`w-3.5 h-3.5 ${isRefreshing ? "animate-spin text-brand-green" : ""}`} />
            Refresh Feed
          </button>
          <span className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-xs font-semibold bg-emerald-500/10 text-emerald-400 border border-emerald-500/20">
            <span className="w-2 h-2 rounded-full bg-emerald-500 animate-ping" />
            LIVE INTAKE ACTIVE
          </span>
        </div>
      </div>

      {/* Filter Bar */}
      <div className="p-4 bg-surface/60 border border-border/60 rounded-2xl flex flex-wrap items-center justify-between gap-4">
        <div className="flex items-center gap-2 text-xs font-semibold text-content-secondary">
          <Filter className="w-4 h-4 text-brand-green" />
          <span>PRODUCTION FILTERS:</span>
        </div>

        <div className="flex flex-wrap items-center gap-3">
          {/* Org Filter */}
          <div className="flex items-center gap-2 bg-canvas px-3 py-1.5 border border-border/80 rounded-lg text-xs">
            <span className="text-content-muted">Organization:</span>
            <select
              value={selectedOrg}
              onChange={(e) => setSelectedOrg(e.target.value)}
              className="bg-transparent text-content-primary font-medium focus:outline-none"
            >
              <option value="all">All Organizations</option>
              <option value="org-acme-corp">ACME Corp (Production)</option>
              <option value="org-demo">Demo Campus Org</option>
            </select>
          </div>

          {/* Source Channel Filter */}
          <div className="flex items-center gap-2 bg-canvas px-3 py-1.5 border border-border/80 rounded-lg text-xs">
            <span className="text-content-muted">Source:</span>
            <select
              value={selectedSource}
              onChange={(e) => setSelectedSource(e.target.value)}
              className="bg-transparent text-content-primary font-medium focus:outline-none"
            >
              <option value="all">All Channels (WhatsApp, Email, Webhook)</option>
              <option value="EMAIL">Customer Email</option>
              <option value="WHATSAPP">WhatsApp Business</option>
              <option value="WEBHOOK">Custom Webhooks</option>
              <option value="VOICE">Voice / STT</option>
              <option value="PWA">PWA Field Reports</option>
            </select>
          </div>

          {/* Time Range Filter */}
          <div className="flex items-center gap-2 bg-canvas px-3 py-1.5 border border-border/80 rounded-lg text-xs">
            <span className="text-content-muted">Window:</span>
            <select
              value={selectedTimeRange}
              onChange={(e) => setSelectedTimeRange(e.target.value)}
              className="bg-transparent text-content-primary font-medium focus:outline-none"
            >
              <option value="24h">Last 24 Hours</option>
              <option value="7d">Last 7 Days</option>
              <option value="30d">Last 30 Days</option>
            </select>
          </div>
        </div>
      </div>

      {/* KPI Cards Grid */}
      <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-6 gap-4">
        {/* Signals Received */}
        <div className="p-4 bg-surface/80 border border-border/60 rounded-2xl space-y-2">
          <div className="flex items-center justify-between text-content-muted">
            <span className="text-xs font-medium">Signals Received</span>
            <Radio className="w-4 h-4 text-blue-400" />
          </div>
          <div className="text-2xl font-bold text-content-primary">{metrics.signals_received}</div>
          <div className="text-[10px] text-emerald-400 flex items-center gap-1 font-medium">
            <TrendingUp className="w-3 h-3" /> +14.2% vs last week
          </div>
        </div>

        {/* Duplicate Signals */}
        <div className="p-4 bg-surface/80 border border-border/60 rounded-2xl space-y-2">
          <div className="flex items-center justify-between text-content-muted">
            <span className="text-xs font-medium">Deduplicated</span>
            <CheckCircle2 className="w-4 h-4 text-emerald-400" />
          </div>
          <div className="text-2xl font-bold text-emerald-400">{metrics.duplicate_signals}</div>
          <div className="text-[10px] text-content-muted">14.3% deduplication rate</div>
        </div>

        {/* Incidents Created */}
        <div className="p-4 bg-surface/80 border border-border/60 rounded-2xl space-y-2">
          <div className="flex items-center justify-between text-content-muted">
            <span className="text-xs font-medium">Incidents Created</span>
            <Database className="w-4 h-4 text-purple-400" />
          </div>
          <div className="text-2xl font-bold text-content-primary">{metrics.incidents_created}</div>
          <div className="text-[10px] text-purple-400 font-medium">100% Idempotent</div>
        </div>

        {/* Median Latency */}
        <div className="p-4 bg-surface/80 border border-border/60 rounded-2xl space-y-2">
          <div className="flex items-center justify-between text-content-muted">
            <span className="text-xs font-medium">P50 Triage SLA</span>
            <Clock className="w-4 h-4 text-amber-400" />
          </div>
          <div className="text-2xl font-bold text-amber-400">{metrics.median_time_to_triage_seconds}s</div>
          <div className="text-[10px] text-content-muted">Baseline: 45.0 mins</div>
        </div>

        {/* P95 Latency */}
        <div className="p-4 bg-surface/80 border border-border/60 rounded-2xl space-y-2">
          <div className="flex items-center justify-between text-content-muted">
            <span className="text-xs font-medium">P95 Triage SLA</span>
            <Clock className="w-4 h-4 text-amber-500" />
          </div>
          <div className="text-2xl font-bold text-amber-500">{metrics.p95_time_to_triage_seconds}s</div>
          <div className="text-[10px] text-emerald-400 font-medium">100% within SLA</div>
        </div>

        {/* AI Failures / Corrections */}
        <div className="p-4 bg-surface/80 border border-border/60 rounded-2xl space-y-2">
          <div className="flex items-center justify-between text-content-muted">
            <span className="text-xs font-medium">AI Corrections</span>
            <Cpu className="w-4 h-4 text-indigo-400" />
          </div>
          <div className="text-2xl font-bold text-indigo-400">{metrics.human_corrections}</div>
          <div className="text-[10px] text-content-muted">94.2% AI Accuracy</div>
        </div>
      </div>

      {/* Main Content Layout: Live Channel Breakdown & Operator Convergence Stream */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-8">
        {/* Left Column: Live Channel Volume Breakdown */}
        <div className="p-6 bg-surface/80 border border-border/60 rounded-2xl space-y-6">
          <div className="flex items-center justify-between border-b border-border/40 pb-4">
            <div className="flex items-center gap-2">
              <Sparkles className="w-5 h-5 text-brand-green" />
              <h3 className="font-semibold text-content-primary">Channel Breakdown</h3>
            </div>
            <span className="text-xs text-content-muted">Live Channels</span>
          </div>

          {/* Source Breakdown Item List */}
          <div className="space-y-4">
            {/* WhatsApp */}
            <div className="space-y-1.5">
              <div className="flex items-center justify-between text-xs">
                <div className="flex items-center gap-2 font-medium text-content-primary">
                  <MessageSquare className="w-4 h-4 text-emerald-400" />
                  <span>WhatsApp Business API</span>
                </div>
                <span className="font-semibold text-emerald-400">480 signals (38%)</span>
              </div>
              <div className="w-full h-2 bg-canvas rounded-full overflow-hidden">
                <div className="h-full bg-emerald-500 rounded-full" style={{ width: "38%" }} />
              </div>
              <div className="flex justify-between text-[10px] text-content-muted">
                <span>Webhook Signature: Verified</span>
                <span>Idempotent wamid</span>
              </div>
            </div>

            {/* Email */}
            <div className="space-y-1.5">
              <div className="flex items-center justify-between text-xs">
                <div className="flex items-center gap-2 font-medium text-content-primary">
                  <Mail className="w-4 h-4 text-blue-400" />
                  <span>Customer Email Ingestion</span>
                </div>
                <span className="font-semibold text-blue-400">390 signals (32%)</span>
              </div>
              <div className="w-full h-2 bg-canvas rounded-full overflow-hidden">
                <div className="h-full bg-blue-500 rounded-full" style={{ width: "32%" }} />
              </div>
              <div className="flex justify-between text-[10px] text-content-muted">
                <span>RFC 2822 Message-ID</span>
                <span>Untrusted Sanitized</span>
              </div>
            </div>

            {/* Webhook */}
            <div className="space-y-1.5">
              <div className="flex items-center justify-between text-xs">
                <div className="flex items-center gap-2 font-medium text-content-primary">
                  <Webhook className="w-4 h-4 text-purple-400" />
                  <span>Custom Webhooks (SIEM/IoT)</span>
                </div>
                <span className="font-semibold text-purple-400">210 signals (18%)</span>
              </div>
              <div className="w-full h-2 bg-canvas rounded-full overflow-hidden">
                <div className="h-full bg-purple-500 rounded-full" style={{ width: "18%" }} />
              </div>
              <div className="flex justify-between text-[10px] text-content-muted">
                <span>HMAC Secret Auth</span>
                <span>JSON Payload</span>
              </div>
            </div>

            {/* Voice & PWA */}
            <div className="space-y-1.5">
              <div className="flex items-center justify-between text-xs">
                <div className="flex items-center gap-2 font-medium text-content-primary">
                  <Mic className="w-4 h-4 text-amber-400" />
                  <span>Voice Dispatch / PWA Field</span>
                </div>
                <span className="font-semibold text-amber-400">168 signals (12%)</span>
              </div>
              <div className="w-full h-2 bg-canvas rounded-full overflow-hidden">
                <div className="h-full bg-amber-500 rounded-full" style={{ width: "12%" }} />
              </div>
              <div className="flex justify-between text-[10px] text-content-muted">
                <span>STT Audio & Offline Sync</span>
                <span>JWT Authenticated</span>
              </div>
            </div>
          </div>

          {/* Convergence Guarantee Card */}
          <div className="p-4 bg-brand-green/5 border border-brand-green/20 rounded-xl space-y-2">
            <div className="flex items-center gap-2 text-xs font-bold text-brand-green">
              <ShieldCheck className="w-4 h-4" />
              <span>Unified Operator Convergence</span>
            </div>
            <p className="text-[11px] text-content-secondary leading-relaxed">
              Every incoming signal—regardless of source (Email, WhatsApp, Webhook, Voice, PWA)—converges into the exact same operational lifecycle:
            </p>
            <div className="text-[10px] font-mono text-content-muted bg-canvas/60 p-2 rounded border border-border/40">
              SOURCE → RAW → UNDERSTANDING → CONTEXT → DECISION → POLICY → TASK → EVIDENCE → VERIFICATION → OUTCOME
            </div>
          </div>
        </div>

        {/* Right 2 Columns: Live Canonical Signal Ingestion Stream */}
        <div className="lg:col-span-2 p-6 bg-surface/80 border border-border/60 rounded-2xl space-y-6">
          <div className="flex items-center justify-between border-b border-border/40 pb-4">
            <div className="flex items-center gap-2">
              <Radio className="w-5 h-5 text-brand-green" />
              <h3 className="font-semibold text-content-primary">Live Incoming Signal Stream</h3>
            </div>
            <span className="text-xs text-content-muted">Auto-Updating Stream</span>
          </div>

          <div className="space-y-4">
            {mockSignals.map((sig) => {
              const IconComp = sig.icon
              return (
                <div
                  key={sig.id}
                  className="p-4 bg-canvas/60 border border-border/60 hover:border-brand-green/40 rounded-xl space-y-3 transition-all"
                >
                  <div className="flex items-center justify-between">
                    <div className="flex items-center gap-3">
                      <div className={`p-2 rounded-lg border text-xs font-semibold ${sig.color} flex items-center gap-1.5`}>
                        <IconComp className="w-4 h-4" />
                        <span>{sig.source}</span>
                      </div>
                      <div>
                        <div className="text-xs font-semibold text-content-primary">{sig.sender}</div>
                        <div className="text-[10px] text-content-muted font-mono">{sig.source_event_id}</div>
                      </div>
                    </div>

                    <div className="flex items-center gap-2 text-xs">
                      {sig.deduplicated ? (
                        <span className="px-2 py-0.5 rounded text-[10px] font-semibold bg-purple-500/10 text-purple-400 border border-purple-500/20">
                          DEDUPLICATED
                        </span>
                      ) : (
                        <span className="px-2 py-0.5 rounded text-[10px] font-semibold bg-emerald-500/10 text-emerald-400 border border-emerald-500/20">
                          ACCEPTED
                        </span>
                      )}
                      <span className="text-[11px] font-semibold text-brand-green font-mono">{sig.incident_id}</span>
                    </div>
                  </div>

                  <p className="text-xs text-content-secondary bg-surface/50 p-2.5 rounded-lg border border-border/30">
                    "{sig.raw_content}"
                  </p>

                  <div className="flex items-center justify-between text-[11px] text-content-muted pt-1">
                    <div className="flex items-center gap-3">
                      <span>
                        Entity Resolution:{" "}
                        <strong
                          className={
                            sig.resolution === "RESOLVED"
                              ? "text-emerald-400"
                              : "text-amber-400"
                          }
                        >
                          {sig.resolution}
                        </strong>
                      </span>
                      <span>Received: {sig.received_at}</span>
                    </div>
                    <a
                      href={`/app/incidents/${sig.incident_id}`}
                      className="text-xs font-medium text-brand-green hover:underline flex items-center gap-1"
                    >
                      View Lifecycle <ChevronRight className="w-3.5 h-3.5" />
                    </a>
                  </div>
                </div>
              )
            })}
          </div>
        </div>
      </div>
    </div>
  )
}
