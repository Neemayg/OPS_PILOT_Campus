"use client"

import { useCallback, useEffect, useState } from "react"
import Link from "next/link"
import { Card } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { PlusCircle, RefreshCw, Bell, HardHat, Clock, CheckCircle2, FileText, Loader2 } from "lucide-react"
import {
  LifecycleApi,
  LifecycleIncident,
  NotificationsApi,
  NotificationItem,
  fileUrl,
} from "@/domain/api/client"
import { StageTracker, formatEta, priorityTone } from "@/components/lifecycle/StageTracker"

export default function ReporterDashboard() {
  const [incidents, setIncidents] = useState<LifecycleIncident[]>([])
  const [notifications, setNotifications] = useState<NotificationItem[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)

  const load = useCallback(async (quiet = false) => {
    if (!quiet) setLoading(true)
    try {
      const [mine, notifs] = await Promise.all([
        LifecycleApi.myReports(),
        NotificationsApi.list().catch(() => [] as NotificationItem[]),
      ])
      setIncidents(mine.incidents || [])
      setNotifications(Array.isArray(notifs) ? notifs : [])
      setError(null)
    } catch (e) {
      setError((e as Error)?.message || "Could not load your reports")
    } finally {
      setLoading(false)
    }
  }, [])

  useEffect(() => {
    // eslint-disable-next-line react-hooks/set-state-in-effect -- initial fetch; state is set after await
    void load(true)
    const t = setInterval(() => load(true), 15000)
    return () => clearInterval(t)
  }, [load])

  const open = incidents.filter((i) => ["RECEIVED", "TRIAGED", "ESCALATED"].includes(i.stage)).length
  const working = incidents.filter((i) => ["DISPATCHED", "ACCEPTED", "IN_PROGRESS", "AWAITING_VERIFICATION"].includes(i.stage)).length
  const resolved = incidents.filter((i) => i.stage === "RESOLVED").length

  return (
    <div className="max-w-5xl mx-auto space-y-6">
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4 border-b border-[var(--color-border)] pb-5">
        <div>
          <h1 className="text-2xl font-bold tracking-tight text-[var(--color-content-primary)]">My reports</h1>
          <p className="text-sm text-[var(--color-content-secondary)] mt-0.5">See who is fixing your problem and when they will arrive.</p>
        </div>
        <div className="flex items-center gap-2">
          <Button onClick={() => load()} variant="outline" className="text-xs"><RefreshCw className="h-3.5 w-3.5 mr-1.5" /> Refresh</Button>
          <Link href="/app/reporter/report">
            <Button className="bg-[var(--color-content-primary)] hover:bg-black text-white text-xs"><PlusCircle className="h-4 w-4 mr-1.5" /> Report a problem</Button>
          </Link>
        </div>
      </div>

      <div className="grid grid-cols-3 gap-3">
        {[
          { label: "Waiting", value: open, tone: "text-blue-700" },
          { label: "Being fixed", value: working, tone: "text-amber-700" },
          { label: "Resolved", value: resolved, tone: "text-[var(--color-brand-green-dark)]" },
        ].map((s) => (
          <Card key={s.label} className="bg-[var(--color-surface)] border border-[var(--color-border)] p-4 rounded-xl">
            <p className="text-[10px] font-mono uppercase text-[var(--color-content-secondary)]">{s.label}</p>
            <p className={`text-2xl font-bold mt-0.5 ${s.tone}`}>{s.value}</p>
          </Card>
        ))}
      </div>

      {notifications.length > 0 && (
        <Card className="bg-[var(--color-brand-green-soft)] border border-[var(--color-brand-green)]/20 p-4 rounded-xl">
          <div className="flex items-start gap-3">
            <Bell className="h-5 w-5 text-[var(--color-brand-green-dark)] mt-0.5 shrink-0" />
            <ul className="space-y-1.5 min-w-0">
              {notifications.slice(0, 3).map((n) => (
                <li key={n.id} className="text-sm">
                  <span className="font-semibold text-[var(--color-content-primary)]">{n.title}</span>
                  <span className="text-[var(--color-content-secondary)]"> · {n.message}</span>
                </li>
              ))}
            </ul>
          </div>
        </Card>
      )}

      {error && <div className="p-3 bg-red-50 border border-red-200 rounded-lg text-red-700 text-sm">{error}</div>}

      {loading ? (
        <div className="py-12 text-center text-sm text-[var(--color-content-secondary)] flex items-center justify-center gap-2"><Loader2 className="h-4 w-4 animate-spin" /> Loading your reports…</div>
      ) : incidents.length === 0 ? (
        <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-10 text-center rounded-xl">
          <FileText className="h-10 w-10 text-[var(--color-content-muted)] mx-auto mb-3" />
          <p className="font-medium">No reports yet</p>
          <Link href="/app/reporter/report" className="inline-block mt-4"><Button className="bg-[var(--color-content-primary)] text-white text-xs">Report your first problem</Button></Link>
        </Card>
      ) : (
        <div className="space-y-4">
          {incidents.map((inc) => <ReportCard key={inc.id} inc={inc} />)}
        </div>
      )}
    </div>
  )
}

function ReportCard({ inc }: { inc: LifecycleIncident }) {
  const eta = formatEta(inc)
  const before = inc.attachments.find((a) => a.kind === "PHOTO")
  const proof = inc.evidence.filter((e) => e.url)
  const tech = inc.task?.technician_name

  return (
    <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-5 rounded-xl space-y-4">
      <div className="flex flex-col sm:flex-row sm:items-start justify-between gap-3">
        <div className="min-w-0 space-y-1">
          <div className="flex flex-wrap items-center gap-2">
            <span className="font-mono text-xs font-bold text-[var(--color-content-primary)]">{inc.id}</span>
            {inc.decision && <span className={`text-[10px] font-mono px-2 py-0.5 rounded border ${priorityTone(inc.decision.priority)}`}>{inc.decision.priority}</span>}
            {inc.decision && <span className="text-[10px] font-mono px-2 py-0.5 rounded border border-[var(--color-border)] text-[var(--color-content-secondary)]">{inc.decision.routing.replace("_", " ")}</span>}
          </div>
          <p className="text-sm text-[var(--color-content-primary)] line-clamp-2">{inc.raw_signal}</p>
          <p className="text-[11px] font-mono text-[var(--color-content-muted)]">Reported {new Date(inc.created_at).toLocaleString()}</p>
        </div>
        <span className={`shrink-0 text-xs font-medium px-2.5 py-1 rounded-full ${inc.stage === "RESOLVED" ? "bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)]" : "bg-amber-50 text-amber-800"}`}>
          {inc.stage_label}
        </span>
      </div>

      <StageTracker stage={inc.stage} />

      {tech && (
        <div className="flex flex-wrap items-center gap-x-5 gap-y-2 rounded-lg bg-[var(--color-soft-surface)] border border-[var(--color-border)] px-4 py-3 text-sm">
          <span className="flex items-center gap-2"><HardHat className="h-4 w-4 text-[var(--color-content-secondary)]" /> <b>{tech}</b></span>
          {eta && <span className="flex items-center gap-2 text-amber-800"><Clock className="h-4 w-4" /> {eta}</span>}
          {inc.field?.eta_note && <span className="text-[var(--color-content-secondary)] text-xs">“{inc.field.eta_note}”</span>}
          {inc.stage === "DISPATCHED" && <span className="text-xs text-[var(--color-content-secondary)]">Waiting for the technician to accept</span>}
          {inc.stage === "RESOLVED" && <span className="flex items-center gap-1.5 text-[var(--color-brand-green-dark)] text-xs"><CheckCircle2 className="h-4 w-4" /> Fixed and verified</span>}
        </div>
      )}

      {(before || proof.length > 0) && (
        <div className="flex gap-3 overflow-x-auto">
          {before && (
            <figure className="shrink-0">
              {/* eslint-disable-next-line @next/next/no-img-element */}
              <img src={fileUrl(before.url)} alt="Reported problem" className="h-24 w-32 object-cover rounded-md border border-[var(--color-border)]" />
              <figcaption className="text-[10px] font-mono text-[var(--color-content-muted)] mt-1">Your photo</figcaption>
            </figure>
          )}
          {proof.map((e) => (
            <figure key={e.id} className="shrink-0">
              {/* eslint-disable-next-line @next/next/no-img-element */}
              <img src={fileUrl(e.url)} alt="Technician proof" className="h-24 w-32 object-cover rounded-md border border-[var(--color-brand-green)]/40" />
              <figcaption className="text-[10px] font-mono text-[var(--color-brand-green-dark)] mt-1">Proof of fix</figcaption>
            </figure>
          ))}
        </div>
      )}
    </Card>
  )
}
