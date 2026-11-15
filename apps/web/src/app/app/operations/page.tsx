"use client"

import { useCallback, useEffect, useState } from "react"
import { Card } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import {
  RefreshCw, Loader2, Send, ShieldAlert, HardHat, Clock, CheckCircle2, RotateCcw, Sparkles, Brain, MapPin, AlertTriangle, Trash2,
} from "lucide-react"
import {
  LifecycleApi,
  LifecycleIncident,
  OperationsBoard,
  AiDecision,
  AdminReportRow,
  TechnicianSuggestion,
  fileUrl,
} from "@/domain/api/client"
import { StageTracker, formatEta, priorityTone } from "@/components/lifecycle/StageTracker"

type Tab = "ai" | "needs" | "field" | "learning" | "reports"

export default function OperationsPage() {
  const [board, setBoard] = useState<OperationsBoard | null>(null)
  const [techs, setTechs] = useState<TechnicianSuggestion[]>([])
  const [tab, setTab] = useState<Tab>("ai")
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [role, setRole] = useState("")

  const load = useCallback(async (quiet = false) => {
    if (!quiet) setLoading(true)
    try {
      const [b, t] = await Promise.all([LifecycleApi.board(), LifecycleApi.technicians()])
      setBoard(b)
      setTechs(t)
      setError(null)
      if (typeof window !== "undefined") setRole(localStorage.getItem("opspilot_user_role") || "")
    } catch (e) {
      setError((e as Error)?.message || "Could not load the operations board")
    } finally {
      setLoading(false)
    }
  }, [])

  useEffect(() => {
    // eslint-disable-next-line react-hooks/set-state-in-effect -- initial fetch; state is set after await
    void load(true)
    const t = setInterval(() => load(true), 20000)
    return () => clearInterval(t)
  }, [load])

  const needsCount = (board?.needs_dispatch.length ?? 0) + (board?.awaiting_verification.length ?? 0)
  const isAdmin = role === "ADMIN"
  const tabs: { id: Tab; label: string; count?: number; alert?: boolean }[] = [
    { id: "ai", label: "AI activity", count: board?.ai_stats.handled_by_ai },
    { id: "needs", label: "Needs you", count: needsCount, alert: needsCount > 0 },
    { id: "field", label: "In the field", count: board?.in_field.length },
    { id: "learning", label: "What the system learned", count: board?.learning.total_learned_cycles },
    ...(isAdmin ? [{ id: "reports" as Tab, label: "Manage reports" }] : []),
  ]

  return (
    <div className="max-w-6xl mx-auto space-y-5">
      <div className="flex items-center justify-between gap-4 border-b border-[var(--color-border)] pb-4">
        <div>
          <h1 className="text-2xl font-bold tracking-tight text-[var(--color-content-primary)] flex items-center gap-2"><Brain className="h-6 w-6" /> OpsPilot AI operations</h1>
          <p className="text-sm text-[var(--color-content-secondary)]">OpsPilot dispatches technicians and verifies fixes by itself. You step in only when it asks, or to override it.</p>
        </div>
        <Button variant="outline" onClick={() => load()} className="text-xs"><RefreshCw className="h-3.5 w-3.5 mr-1.5" /> Refresh</Button>
      </div>

      {board && (
        <div className="grid grid-cols-2 sm:grid-cols-4 gap-3">
          {[
            { label: "Decisions made by AI", value: board.ai_stats.handled_by_ai, tone: "text-[var(--color-brand-green-dark)]" },
            { label: "Waiting for you", value: needsCount, tone: needsCount ? "text-amber-700" : "text-[var(--color-content-primary)]" },
            { label: "In the field", value: board.in_field.length, tone: "text-blue-700" },
            { label: "Learned cycles", value: board.learning.total_learned_cycles, tone: "text-[var(--color-content-primary)]" },
          ].map((s) => (
            <Card key={s.label} className="bg-[var(--color-surface)] border border-[var(--color-border)] p-3 rounded-xl">
              <p className="text-[10px] font-mono uppercase text-[var(--color-content-secondary)]">{s.label}</p>
              <p className={`text-2xl font-bold tabular-nums ${s.tone}`}>{s.value}</p>
            </Card>
          ))}
        </div>
      )}

      <div className="flex gap-1 overflow-x-auto border-b border-[var(--color-border)]" role="tablist">
        {tabs.map((t) => (
          <button key={t.id} role="tab" aria-selected={tab === t.id} onClick={() => setTab(t.id)}
            className={`px-3 py-2 text-sm whitespace-nowrap border-b-2 -mb-px ${tab === t.id ? "border-[var(--color-brand-green)] text-[var(--color-content-primary)] font-medium" : "border-transparent text-[var(--color-content-secondary)]"}`}>
            {t.label}
            {typeof t.count === "number" && (
              <span className={`ml-1.5 text-[10px] font-mono px-1.5 py-0.5 rounded-full border ${t.alert ? "bg-amber-100 border-amber-300 text-amber-900" : "bg-[var(--color-soft-surface)] border-[var(--color-border)]"}`}>{t.count}</span>
            )}
          </button>
        ))}
      </div>

      {error && <div className="p-3 bg-red-50 border border-red-200 rounded-lg text-red-700 text-sm">{error}</div>}

      {loading || !board ? (
        <div className="py-12 text-center text-sm flex items-center justify-center gap-2"><Loader2 className="h-4 w-4 animate-spin" /> Loading…</div>
      ) : tab === "ai" ? (
        <AiFeed decisions={board.ai_decisions} onDone={() => load(true)} />
      ) : tab === "needs" ? (
        <div className="space-y-6">
          {needsCount === 0 && (
            <Card className="p-8 text-center text-sm text-[var(--color-content-secondary)] bg-[var(--color-surface)] border border-[var(--color-border)] rounded-xl">
              Nothing needs you. OpsPilot is handling everything.
            </Card>
          )}
          {board.needs_dispatch.length > 0 && (
            <section className="space-y-3">
              <h2 className="text-sm font-semibold">Dispatch decisions OpsPilot handed to you ({board.needs_dispatch.length})</h2>
              {board.needs_dispatch.map((i) => <DispatchCard key={i.id} inc={i} techs={techs} onDone={() => load(true)} />)}
            </section>
          )}
          {board.awaiting_verification.length > 0 && (
            <section className="space-y-3">
              <h2 className="text-sm font-semibold">Fixes OpsPilot could not confirm ({board.awaiting_verification.length})</h2>
              {board.awaiting_verification.map((i) => <VerifyCard key={i.id} inc={i} onDone={() => load(true)} />)}
            </section>
          )}
        </div>
      ) : tab === "field" ? (
        <List empty="No technicians in the field right now." items={board.in_field} render={(i) => <FieldCard key={i.id} inc={i} techs={techs} onDone={() => load(true)} />} />
      ) : tab === "reports" ? (
        <ReportsManager onDone={() => load(true)} />
      ) : (
        <LearningPanel board={board} />
      )}
    </div>
  )
}

function AiReasonList({ d }: { d: AiDecision }) {
  return (
    <ul className="mt-1 text-xs text-[var(--color-content-secondary)] list-disc pl-4 space-y-0.5">
      {d.reasons.slice(0, 5).map((r, i) => <li key={i}>{r}</li>)}
    </ul>
  )
}

const OUTCOME_STYLE: Record<string, { label: string; tone: string }> = {
  ASSIGNED: { label: "Dispatched", tone: "bg-blue-50 text-blue-800 border-blue-200" },
  VERIFIED: { label: "Verified & closed", tone: "bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] border-[var(--color-brand-green)]/30" },
  REWORK: { label: "Sent back for rework", tone: "bg-amber-50 text-amber-900 border-amber-300" },
  NEEDS_HUMAN: { label: "Asked a human", tone: "bg-red-50 text-red-800 border-red-200" },
}

function AiFeed({ decisions, onDone }: { decisions: AiDecision[]; onDone: () => void }) {
  if (decisions.length === 0) {
    return <Card className="p-8 text-center text-sm text-[var(--color-content-secondary)] bg-[var(--color-surface)] border border-[var(--color-border)] rounded-xl">No AI decisions yet. They appear here as reports come in.</Card>
  }
  return <div className="space-y-3">{decisions.map((d) => <AiDecisionCard key={d.id} d={d} onDone={onDone} />)}</div>
}

function AiDecisionCard({ d, onDone }: { d: AiDecision; onDone: () => void }) {
  const [open, setOpen] = useState(false)
  const [reason, setReason] = useState("")
  const [busy, setBusy] = useState(false)
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null)
  const style = OUTCOME_STYLE[d.outcome] || { label: d.outcome, tone: "border-[var(--color-border)]" }

  const doOverride = async () => {
    setBusy(true)
    setMsg(null)
    try {
      await LifecycleApi.overrideAi(d.id, reason.trim())
      setMsg({ ok: true, text: "Overridden: the job is closed and the reporter was notified. Recorded in the audit log." })
      onDone()
    } catch (e) {
      setMsg({ ok: false, text: (e as Error)?.message || "Override failed" })
    } finally {
      setBusy(false)
    }
  }

  return (
    <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-4 rounded-xl">
      <div className="flex flex-wrap items-center gap-2">
        <span className={`text-[10px] font-mono px-2 py-0.5 rounded border ${style.tone}`}>{d.kind === "DISPATCH" ? "DISPATCH" : "VERIFY"} · {style.label}</span>
        <span className="font-mono text-xs font-bold">{d.incident_id}</span>
        {typeof d.confidence === "number" && <span className="text-[10px] font-mono text-[var(--color-content-secondary)]">{Math.round(d.confidence * 100)}% confidence</span>}
        <span className="text-[10px] font-mono text-[var(--color-content-muted)] ml-auto">{new Date(d.created_at).toLocaleString()}</span>
      </div>
      <p className="text-sm font-medium mt-1.5 text-[var(--color-content-primary)]">{d.summary}</p>
      {d.incident_summary && <p className="text-xs text-[var(--color-content-secondary)] line-clamp-1">{d.incident_summary}</p>}
      <AiReasonList d={d} />
      {d.resolved_at && d.resolution && (
        <p className="text-[11px] font-mono mt-1.5 text-[var(--color-content-muted)]">Handled by {d.resolved_by}: {d.resolution}</p>
      )}
      {d.can_override && (
        <div className="mt-2">
          {!open ? (
            <Button variant="outline" onClick={() => setOpen(true)} className="text-xs border-amber-300 text-amber-900">
              <ShieldAlert className="h-3.5 w-3.5 mr-1.5" /> Override AI
            </Button>
          ) : (
            <div className="flex flex-col sm:flex-row gap-2">
              <input value={reason} onChange={(e) => setReason(e.target.value)} placeholder="Why the AI is wrong (e.g. inspected on site, unit is dry)"
                className="flex-1 bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg px-3 py-1.5 text-sm" />
              <Button disabled={busy || reason.trim().length < 5} onClick={doOverride} className="bg-[var(--color-content-primary)] text-white text-xs">
                {busy ? <Loader2 className="h-4 w-4 animate-spin mr-1.5" /> : <CheckCircle2 className="h-4 w-4 mr-1.5" />} Override & close job
              </Button>
              <Button variant="outline" onClick={() => setOpen(false)} className="text-xs">Cancel</Button>
            </div>
          )}
        </div>
      )}
      {msg && <p className={`text-xs mt-2 ${msg.ok ? "text-[var(--color-brand-green-dark)]" : "text-red-700"}`}>{msg.text}</p>}
    </Card>
  )
}

function ReportsManager({ onDone }: { onDone: () => void }) {
  const [rows, setRows] = useState<AdminReportRow[]>([])
  const [loading, setLoading] = useState(true)
  const [selected, setSelected] = useState<Set<string>>(new Set())
  const [minAge, setMinAge] = useState(0)
  const [status, setStatus] = useState("all")
  const [reason, setReason] = useState("")
  const [confirming, setConfirming] = useState(false)
  const [busy, setBusy] = useState(false)
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null)

  const load = useCallback(async () => {
    try {
      setRows(await LifecycleApi.adminReports())
    } catch (e) {
      setMsg({ ok: false, text: (e as Error)?.message || "Could not load reports" })
    } finally {
      setLoading(false)
    }
  }, [])
  useEffect(() => {
    // eslint-disable-next-line react-hooks/set-state-in-effect -- initial fetch; state is set after await
    void load()
  }, [load])

  const visible = rows.filter((r) => r.age_days >= minAge && (status === "all" || (status === "resolved" ? r.status === "resolved" : r.status !== "resolved")))
  const allChecked = visible.length > 0 && visible.every((r) => selected.has(r.id))
  const toggle = (id: string) => setSelected((s) => { const n = new Set(s); if (n.has(id)) n.delete(id); else n.add(id); return n })
  const toggleAll = () => setSelected((s) => { const n = new Set(s); if (allChecked) visible.forEach((r) => n.delete(r.id)); else visible.forEach((r) => n.add(r.id)); return n })

  const doDelete = async () => {
    setBusy(true)
    setMsg(null)
    try {
      const ids = [...selected]
      const res = await LifecycleApi.deleteReports(ids, reason.trim())
      setMsg({ ok: true, text: `Deleted ${res.deleted.length} report(s). The deletion and reason are kept in the audit log.` })
      setSelected(new Set())
      setReason("")
      setConfirming(false)
      await load()
      onDone()
    } catch (e) {
      setMsg({ ok: false, text: (e as Error)?.message || "Delete failed" })
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="space-y-3">
      <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-4 rounded-xl space-y-3">
        <div className="flex flex-wrap items-end gap-3 text-sm">
          <label className="flex flex-col gap-1">
            <span className="text-[10px] font-mono uppercase text-[var(--color-content-secondary)]">Older than</span>
            <select value={minAge} onChange={(e) => setMinAge(Number(e.target.value))} className="bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg px-2 py-1.5">
              <option value={0}>Any age</option>
              <option value={1}>1 day</option>
              <option value={7}>7 days</option>
              <option value={30}>30 days</option>
              <option value={90}>90 days</option>
            </select>
          </label>
          <label className="flex flex-col gap-1">
            <span className="text-[10px] font-mono uppercase text-[var(--color-content-secondary)]">Status</span>
            <select value={status} onChange={(e) => setStatus(e.target.value)} className="bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg px-2 py-1.5">
              <option value="all">All</option>
              <option value="open">Open</option>
              <option value="resolved">Resolved</option>
            </select>
          </label>
          <span className="text-xs text-[var(--color-content-secondary)]">{visible.length} shown · {selected.size} selected</span>
        </div>
        {selected.size > 0 && (
          !confirming ? (
            <Button variant="outline" onClick={() => setConfirming(true)} className="text-xs border-red-300 text-red-700"><Trash2 className="h-3.5 w-3.5 mr-1.5" /> Delete {selected.size} selected</Button>
          ) : (
            <div className="rounded-lg border border-red-200 bg-red-50 p-3 space-y-2">
              <p className="text-sm text-red-800 font-medium">Permanently delete {selected.size} report(s)?</p>
              <p className="text-xs text-red-700">This removes the reports, their tasks, photos and learned history. It cannot be undone. The audit log keeps who deleted them and why.</p>
              <div className="flex flex-col sm:flex-row gap-2">
                <input value={reason} onChange={(e) => setReason(e.target.value)} placeholder="Reason (e.g. duplicate, test data, no longer valid)"
                  className="flex-1 bg-white border border-red-200 rounded-lg px-3 py-1.5 text-sm" />
                <Button disabled={busy || reason.trim().length < 3} onClick={doDelete} className="bg-red-600 hover:bg-red-700 text-white text-xs">
                  {busy ? <Loader2 className="h-4 w-4 animate-spin mr-1.5" /> : <Trash2 className="h-4 w-4 mr-1.5" />} Delete permanently
                </Button>
                <Button variant="outline" onClick={() => setConfirming(false)} className="text-xs">Cancel</Button>
              </div>
            </div>
          )
        )}
        {msg && <p className={`text-xs ${msg.ok ? "text-[var(--color-brand-green-dark)]" : "text-red-700"}`}>{msg.text}</p>}
      </Card>

      {loading ? (
        <div className="py-8 text-center text-sm flex items-center justify-center gap-2"><Loader2 className="h-4 w-4 animate-spin" /> Loading reports…</div>
      ) : (
        <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] rounded-xl overflow-x-auto">
          <table className="w-full text-sm">
            <thead className="text-[10px] font-mono uppercase text-[var(--color-content-secondary)] border-b border-[var(--color-border)]">
              <tr>
                <th className="p-3 text-left w-8"><input type="checkbox" checked={allChecked} onChange={toggleAll} aria-label="Select all shown" /></th>
                <th className="p-3 text-left">Report</th>
                <th className="p-3 text-left">Reporter</th>
                <th className="p-3 text-left">Status</th>
                <th className="p-3 text-right">Age</th>
              </tr>
            </thead>
            <tbody>
              {visible.map((r) => (
                <tr key={r.id} className="border-b border-[var(--color-border)] last:border-0 align-top">
                  <td className="p-3"><input type="checkbox" checked={selected.has(r.id)} onChange={() => toggle(r.id)} aria-label={`Select ${r.id}`} /></td>
                  <td className="p-3 max-w-md"><span className="font-mono text-xs font-bold">{r.id}</span><p className="text-xs text-[var(--color-content-secondary)] line-clamp-2">{r.raw_signal}</p></td>
                  <td className="p-3 text-xs">{r.reporter_name || r.reporter_id || "-"}</td>
                  <td className="p-3 text-xs font-mono">{r.status}{r.task_status ? ` · ${r.task_status}` : ""}</td>
                  <td className="p-3 text-xs text-right tabular-nums whitespace-nowrap">{r.age_days < 1 ? `${Math.round(r.age_days * 24)} h` : `${Math.round(r.age_days)} d`}</td>
                </tr>
              ))}
              {visible.length === 0 && <tr><td colSpan={5} className="p-6 text-center text-sm text-[var(--color-content-secondary)]">No reports match.</td></tr>}
            </tbody>
          </table>
        </Card>
      )}
    </div>
  )
}

function List({ items, empty, render }: { items: LifecycleIncident[]; empty: string; render: (i: LifecycleIncident) => React.ReactNode }) {
  if (items.length === 0) return <Card className="p-8 text-center text-sm text-[var(--color-content-secondary)] bg-[var(--color-surface)] border border-[var(--color-border)] rounded-xl">{empty}</Card>
  return <div className="space-y-4">{items.map(render)}</div>
}

function Header({ inc }: { inc: LifecycleIncident }) {
  return (
    <div className="space-y-1.5">
      <div className="flex flex-wrap items-center gap-2">
        <span className="font-mono text-xs font-bold">{inc.id}</span>
        {inc.decision && <span className={`text-[10px] font-mono px-2 py-0.5 rounded border ${priorityTone(inc.decision.priority)}`}>{inc.decision.priority}</span>}
        {inc.decision && <span className="text-[10px] font-mono px-2 py-0.5 rounded border border-[var(--color-border)]">{inc.decision.routing.replace("_", " ")}</span>}
        {inc.policy && <span className="text-[10px] font-mono px-2 py-0.5 rounded border border-[var(--color-border)] text-[var(--color-content-secondary)]">Policy: {inc.policy.result}</span>}
        {inc.recurrence_count > 0 && <span className="text-[10px] font-mono px-2 py-0.5 rounded border bg-amber-50 border-amber-300 text-amber-800">Recurring · {inc.recurrence_count} past fixes</span>}
      </div>
      <p className="text-sm font-medium text-[var(--color-content-primary)]">{inc.understanding?.issue || "Reported problem"}</p>
      <p className="text-sm text-[var(--color-content-secondary)] line-clamp-3">{inc.raw_signal}</p>
      <p className="text-[11px] font-mono text-[var(--color-content-muted)] flex flex-wrap gap-x-3">
        <span>{inc.reporter_name || inc.reporter_id}</span>
        {inc.location && <span className="inline-flex items-center gap-1"><MapPin className="h-3 w-3" />{inc.location}</span>}
        <span>{new Date(inc.created_at).toLocaleString()}</span>
      </p>
    </div>
  )
}

function DispatchCard({ inc, techs, onDone }: { inc: LifecycleIncident; techs: TechnicianSuggestion[]; onDone: () => void }) {
  const suggestions = inc.suggested_technicians || []
  const [techId, setTechId] = useState(suggestions[0]?.id || techs[0]?.id || "")
  const [busy, setBusy] = useState(false)
  const [err, setErr] = useState<string | null>(null)
  const photo = inc.attachments.find((a) => a.kind === "PHOTO")
  const escalated = inc.stage === "ESCALATED"

  const dispatch = async () => {
    setBusy(true)
    setErr(null)
    try {
      await LifecycleApi.dispatch(inc.id, techId)
      onDone()
    } catch (e) {
      setErr((e as Error)?.message || "Dispatch failed")
    } finally {
      setBusy(false)
    }
  }

  return (
    <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-5 rounded-xl">
      <div className="flex flex-col md:flex-row gap-5">
        <div className="flex-1 min-w-0 space-y-3">
          <Header inc={inc} />
          {escalated && (
            <p className="text-xs p-2.5 rounded-lg bg-red-50 border border-red-200 text-red-800 flex items-start gap-1.5">
              <ShieldAlert className="h-4 w-4 shrink-0" /> Safety escalation. Dispatching records that you, as an authorized manager/admin, take responsibility (rule HUMAN-AUTH-001).
            </p>
          )}
          {inc.decision?.reasoning && <p className="text-xs text-[var(--color-content-secondary)] flex gap-1.5"><Sparkles className="h-3.5 w-3.5 shrink-0 mt-0.5" />{inc.decision.reasoning}</p>}
        </div>
        {photo && (
          // eslint-disable-next-line @next/next/no-img-element
          <img src={fileUrl(photo.url)} alt="Reported problem" className="h-32 w-full md:w-44 object-cover rounded-md border border-[var(--color-border)]" />
        )}
      </div>

      <div className="mt-4 rounded-lg border border-[var(--color-border)] bg-[var(--color-soft-surface)] p-3 space-y-2">
        <p className="text-[10px] font-mono uppercase text-[var(--color-content-secondary)]">Suggested technicians (learned from past verified fixes)</p>
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-2">
          {suggestions.map((t, idx) => (
            <label key={t.id} className={`flex items-start gap-2 rounded-md border p-2 cursor-pointer text-xs ${techId === t.id ? "border-[var(--color-brand-green)] bg-[var(--color-surface)]" : "border-[var(--color-border)]"}`}>
              <input type="radio" name={`tech-${inc.id}`} checked={techId === t.id} onChange={() => setTechId(t.id)} className="mt-0.5" />
              <span className="min-w-0">
                <span className="font-medium text-[var(--color-content-primary)]">{t.name}</span>
                {idx === 0 && <span className="ml-1.5 text-[9px] font-mono px-1 rounded bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)]">BEST MATCH</span>}
                <span className="block text-[var(--color-content-secondary)]">{t.team} · {t.reasons.slice(0, 3).join(" · ")}</span>
              </span>
            </label>
          ))}
        </div>
        <div className="flex flex-wrap items-center gap-2 pt-1">
          <select value={techId} onChange={(e) => setTechId(e.target.value)} className="bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg px-2 py-1.5 text-xs" aria-label="Technician">
            {techs.map((t) => <option key={t.id} value={t.id}>{t.name} ({t.team}){t.source === "registered" ? "" : " · roster"}</option>)}
          </select>
          <Button disabled={busy || !techId} onClick={dispatch} className="bg-[var(--color-content-primary)] text-white text-xs">
            {busy ? <Loader2 className="h-4 w-4 animate-spin mr-1.5" /> : <Send className="h-4 w-4 mr-1.5" />} Dispatch to technician
          </Button>
        </div>
        {err && <p className="text-xs text-red-700">{err}</p>}
      </div>
    </Card>
  )
}

function FieldCard({ inc, techs, onDone }: { inc: LifecycleIncident; techs: TechnicianSuggestion[]; onDone: () => void }) {
  const eta = formatEta(inc)
  const [techId, setTechId] = useState("")
  const [busy, setBusy] = useState(false)
  const [err, setErr] = useState<string | null>(null)
  const canReassign = inc.stage === "DISPATCHED"
  const reassign = async () => {
    setBusy(true)
    setErr(null)
    try {
      await LifecycleApi.dispatch(inc.id, techId, "Reassigned by admin")
      onDone()
    } catch (e) {
      setErr((e as Error)?.message || "Reassign failed")
    } finally {
      setBusy(false)
    }
  }
  return (
    <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-5 rounded-xl space-y-3">
      <Header inc={inc} />
      <StageTracker stage={inc.stage} />
      <div className="flex flex-wrap gap-x-5 gap-y-1 text-sm">
        <span className="flex items-center gap-1.5"><HardHat className="h-4 w-4" /> {inc.task?.technician_name}</span>
        <span className="text-[var(--color-content-secondary)]">{inc.stage_label}</span>
        {eta && <span className="flex items-center gap-1.5 text-amber-800"><Clock className="h-4 w-4" /> {eta}</span>}
      </div>
      {canReassign && (
        <div className="flex flex-wrap items-center gap-2">
          <select value={techId} onChange={(e) => setTechId(e.target.value)} className="bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg px-2 py-1.5 text-xs" aria-label="Reassign technician">
            <option value="">Reassign to…</option>
            {techs.filter((t) => t.id !== inc.task?.assigned_to).map((t) => <option key={t.id} value={t.id}>{t.name} ({t.team})</option>)}
          </select>
          <Button variant="outline" disabled={busy || !techId} onClick={reassign} className="text-xs">
            {busy ? <Loader2 className="h-4 w-4 animate-spin mr-1.5" /> : <Send className="h-4 w-4 mr-1.5" />} Reassign
          </Button>
          {err && <span className="text-xs text-red-700">{err}</span>}
        </div>
      )}
    </Card>
  )
}

function VerifyCard({ inc, onDone }: { inc: LifecycleIncident; onDone: () => void }) {
  const [busy, setBusy] = useState<string | null>(null)
  const [reason, setReason] = useState("")
  const [overrideReason, setOverrideReason] = useState("")
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null)
  const taskId = inc.task?.id || ""
  const before = inc.attachments.find((a) => a.kind === "PHOTO")
  const proofs = inc.evidence.filter((e) => e.url)
  const notes = inc.evidence.filter((e) => e.note)
  const contradictions = inc.evidence.flatMap((e) => e.analysis?.contradictions || [])
  const aiChecked = inc.evidence.some((e) => e.analysis?.provider === "google_gemini")

  const act = async (label: string, fn: () => Promise<unknown>, ok: string) => {
    setBusy(label)
    setMsg(null)
    try {
      await fn()
      setMsg({ ok: true, text: ok })
      onDone()
    } catch (e) {
      setMsg({ ok: false, text: (e as Error)?.message || "Action failed" })
    } finally {
      setBusy(null)
    }
  }

  return (
    <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-5 rounded-xl space-y-4">
      <Header inc={inc} />
      <p className="text-xs text-[var(--color-content-secondary)]">Fixed by <b>{inc.task?.technician_name}</b>{inc.task?.completed_at ? ` at ${new Date(inc.task.completed_at).toLocaleString()}` : ""}</p>

      <div className="grid grid-cols-2 gap-3">
        <figure>
          <figcaption className="text-[10px] font-mono uppercase text-[var(--color-content-secondary)] mb-1">Before (reporter)</figcaption>
          {before
            // eslint-disable-next-line @next/next/no-img-element
            ? <img src={fileUrl(before.url)} alt="Before" className="h-40 w-full object-cover rounded-md border border-[var(--color-border)]" />
            : <div className="h-40 rounded-md border border-dashed border-[var(--color-border)] flex items-center justify-center text-xs text-[var(--color-content-muted)]">No photo reported</div>}
        </figure>
        <figure>
          <figcaption className="text-[10px] font-mono uppercase text-[var(--color-content-secondary)] mb-1">After (technician proof)</figcaption>
          {proofs[0]
            // eslint-disable-next-line @next/next/no-img-element
            ? <img src={fileUrl(proofs[proofs.length - 1].url)} alt="After" className="h-40 w-full object-cover rounded-md border border-[var(--color-brand-green)]/40" />
            : <div className="h-40 rounded-md border border-dashed border-[var(--color-border)] flex items-center justify-center text-xs text-[var(--color-content-muted)]">No proof photo</div>}
        </figure>
      </div>

      <div className={`rounded-lg p-3 text-sm border ${contradictions.length ? "bg-amber-50 border-amber-200 text-amber-900" : "bg-[var(--color-soft-surface)] border-[var(--color-border)]"}`}>
        <p className="font-medium flex items-center gap-1.5">
          {contradictions.length ? <AlertTriangle className="h-4 w-4" /> : <Sparkles className="h-4 w-4" />}
          {contradictions.length ? "Proof check found problems" : aiChecked ? "AI proof check passed" : "Proof check: compare the photos yourself (AI vision not configured)"}
        </p>
        {contradictions.length > 0 && <ul className="text-xs mt-1 list-disc pl-4">{contradictions.map((c, i) => <li key={i}>{c}</li>)}</ul>}
        {inc.evidence.flatMap((e) => e.analysis?.observations || []).slice(0, 3).map((o, i) => <p key={i} className="text-xs text-[var(--color-content-secondary)] mt-0.5">• {o}</p>)}
        {notes.map((n) => <p key={n.id} className="text-xs mt-1">Technician note: “{n.note}”</p>)}
        {inc.verification && <p className="text-[11px] font-mono mt-1 text-[var(--color-content-secondary)]">Verification engine: {inc.verification.result}</p>}
      </div>

      {msg && <div className={`p-2.5 rounded-lg text-sm ${msg.ok ? "bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)]" : "bg-red-50 text-red-700 border border-red-200"}`}>{msg.text}</div>}

      {contradictions.length > 0 && (
        <div className="rounded-lg border border-dashed border-amber-300 p-3 space-y-2">
          <p className="text-xs text-amber-900">
            If you have checked the photos yourself and the fix is genuinely done, an Admin or Triage Manager can override the automated check. Your reason is recorded in the audit log.
          </p>
          <div className="flex flex-col sm:flex-row gap-2">
            <input value={overrideReason} onChange={(e) => setOverrideReason(e.target.value)} placeholder="Why the automated check is wrong (e.g. inspected on site, unit dry)"
              className="flex-1 bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg px-3 py-1.5 text-sm" />
            <Button variant="outline" disabled={!!busy || overrideReason.trim().length < 5}
              onClick={() => act("override", () => LifecycleApi.verify(taskId, undefined, overrideReason.trim()), "Closed by override. Recorded in the audit log, reporter notified.")}
              className="text-xs border-amber-300 text-amber-900">
              {busy === "override" ? <Loader2 className="h-4 w-4 animate-spin mr-1.5" /> : <ShieldAlert className="h-4 w-4 mr-1.5" />} Override & close
            </Button>
          </div>
        </div>
      )}

      <div className="flex flex-col sm:flex-row gap-2">
        <Button disabled={!!busy} onClick={() => act("verify", async () => {
          const check = await LifecycleApi.checkProof(taskId)
          if (check.result === "REWORK_REQUIRED") throw new Error("Proof check says rework is required. Send it back instead.")
          if (check.result === "EVIDENCE_INCOMPLETE") throw new Error("Evidence is incomplete. The technician must upload a proof photo.")
          await LifecycleApi.verify(taskId, "Verified from before/after photos")
        }, "Verified and closed. The reporter has been notified and the outcome was learned.")}
          className="bg-[var(--color-content-primary)] text-white text-xs">
          {busy === "verify" ? <Loader2 className="h-4 w-4 animate-spin mr-1.5" /> : <CheckCircle2 className="h-4 w-4 mr-1.5" />} Verify & close
        </Button>
        <input value={reason} onChange={(e) => setReason(e.target.value)} placeholder="Reason for rework"
          className="flex-1 bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg px-3 py-1.5 text-sm" />
        <Button variant="outline" disabled={!!busy || !reason.trim()} onClick={() => act("rework", () => LifecycleApi.rework(taskId, reason.trim()), "Sent back to the technician.")} className="text-xs">
          {busy === "rework" ? <Loader2 className="h-4 w-4 animate-spin mr-1.5" /> : <RotateCcw className="h-4 w-4 mr-1.5" />} Send back for rework
        </Button>
      </div>
    </Card>
  )
}

function LearningPanel({ board }: { board: OperationsBoard }) {
  const l = board.learning
  return (
    <div className="space-y-4">
      <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-5 rounded-xl">
        <p className="flex items-center gap-2 font-medium"><Brain className="h-5 w-5" /> {l.total_learned_cycles} verified cycles learned</p>
        <ul className="mt-2 text-xs text-[var(--color-content-secondary)] list-disc pl-5 space-y-0.5">
          {l.how_it_learns.map((h, i) => <li key={i}>{h}</li>)}
        </ul>
      </Card>
      {l.categories.length > 0 && (
        <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] rounded-xl overflow-x-auto">
          <table className="w-full text-sm">
            <thead className="text-[10px] font-mono uppercase text-[var(--color-content-secondary)] border-b border-[var(--color-border)]">
              <tr><th className="text-left p-3">Category</th><th className="text-right p-3">Fixes</th><th className="text-right p-3">Avg time</th><th className="text-right p-3">Rework</th><th className="text-right p-3">ETA kept</th><th className="text-left p-3">Best technician</th></tr>
            </thead>
            <tbody>
              {l.categories.map((c) => (
                <tr key={c.category} className="border-b border-[var(--color-border)] last:border-0">
                  <td className="p-3 font-medium">{c.category.replace("_", " ")}</td>
                  <td className="p-3 text-right tabular-nums">{c.verified_resolutions}</td>
                  <td className="p-3 text-right tabular-nums">{c.avg_resolution_minutes != null ? `${Math.round(c.avg_resolution_minutes)} min` : "-"}</td>
                  <td className="p-3 text-right tabular-nums">{c.rework_rate != null ? `${Math.round(c.rework_rate * 100)}%` : "-"}</td>
                  <td className="p-3 text-right tabular-nums">{c.eta_kept_rate != null ? `${Math.round(c.eta_kept_rate * 100)}%` : "-"}</td>
                  <td className="p-3">{c.best_technician ? `${c.best_technician.name} (${c.best_technician.fixes})` : "-"}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </Card>
      )}
      {l.recurring_hotspots.length > 0 && (
        <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-4 rounded-xl text-sm">
          <p className="font-medium mb-1">Recurring hotspots</p>
          {l.recurring_hotspots.map((h) => <p key={h.entity} className="text-xs text-[var(--color-content-secondary)]">{h.entity}: {h.resolutions} fixes</p>)}
        </Card>
      )}
      {l.recent.length > 0 && (
        <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-4 rounded-xl text-sm">
          <p className="font-medium mb-1">Recently learned</p>
          {l.recent.map((r) => <p key={r.incident_id + r.learned_at} className="text-xs text-[var(--color-content-secondary)]"><span className="font-mono">{r.incident_id}</span> · {r.summary}</p>)}
        </Card>
      )}
    </div>
  )
}
