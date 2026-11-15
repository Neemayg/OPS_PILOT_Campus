"use client"

import { useCallback, useEffect, useRef, useState } from "react"
import { Card } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import {
  RefreshCw, Loader2, Camera, CheckCircle2, MapPin, Clock, Play, Send, AlertTriangle, History, Sparkles, X,
} from "lucide-react"
import {
  LifecycleApi,
  LifecycleIncident,
  fileUrl,
  imageFileToJpegDataUrl,
} from "@/domain/api/client"
import { StageTracker, formatEta, priorityTone } from "@/components/lifecycle/StageTracker"

const ETA_OPTIONS = [15, 30, 45, 60, 120, 240]

export default function TechnicianPage() {
  const [jobs, setJobs] = useState<LifecycleIncident[]>([])
  const [me, setMe] = useState("")
  const [selectedId, setSelectedId] = useState<string | null>(null)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)

  const load = useCallback(async (quiet = false) => {
    if (!quiet) setLoading(true)
    try {
      const res = await LifecycleApi.myJobs()
      setJobs(res.jobs || [])
      setMe(res.technician_name)
      setError(null)
      setSelectedId((cur) => cur ?? res.jobs.find((j) => j.stage !== "RESOLVED")?.id ?? res.jobs[0]?.id ?? null)
    } catch (e) {
      setError((e as Error)?.message || "Could not load your jobs")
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

  const active = jobs.filter((j) => j.stage !== "RESOLVED")
  const done = jobs.filter((j) => j.stage === "RESOLVED")
  const selected = jobs.find((j) => j.id === selectedId) || null

  return (
    <div className="max-w-6xl mx-auto space-y-5">
      <div className="flex items-center justify-between gap-4 border-b border-[var(--color-border)] pb-4">
        <div>
          <h1 className="text-2xl font-bold tracking-tight text-[var(--color-content-primary)]">My jobs</h1>
          <p className="text-sm text-[var(--color-content-secondary)]">{me ? `Signed in as ${me}. ` : ""}Accept, travel, fix, and prove the fix with a photo.</p>
        </div>
        <Button variant="outline" onClick={() => load()} className="text-xs"><RefreshCw className="h-3.5 w-3.5 mr-1.5" /> Refresh</Button>
      </div>

      {error && <div className="p-3 bg-red-50 border border-red-200 rounded-lg text-red-700 text-sm">{error}</div>}

      {loading ? (
        <div className="py-12 text-center text-sm flex items-center justify-center gap-2"><Loader2 className="h-4 w-4 animate-spin" /> Loading jobs…</div>
      ) : jobs.length === 0 ? (
        <Card className="p-10 text-center bg-[var(--color-surface)] border border-[var(--color-border)] rounded-xl">
          <p className="font-medium">No jobs assigned to you yet</p>
          <p className="text-sm text-[var(--color-content-secondary)] mt-1">When an admin dispatches a job to you it will appear here.</p>
        </Card>
      ) : (
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-5">
          <div className="space-y-2">
            <p className="text-[10px] font-mono uppercase text-[var(--color-content-secondary)]">Active ({active.length})</p>
            {active.map((j) => <JobListItem key={j.id} job={j} selected={j.id === selectedId} onClick={() => setSelectedId(j.id)} />)}
            {done.length > 0 && <p className="text-[10px] font-mono uppercase text-[var(--color-content-secondary)] pt-3">Completed ({done.length})</p>}
            {done.map((j) => <JobListItem key={j.id} job={j} selected={j.id === selectedId} onClick={() => setSelectedId(j.id)} />)}
          </div>
          <div className="lg:col-span-2">
            {selected ? <JobDetail key={selected.id} job={selected} onChanged={() => load(true)} /> : null}
          </div>
        </div>
      )}
    </div>
  )
}

function JobListItem({ job, selected, onClick }: { job: LifecycleIncident; selected: boolean; onClick: () => void }) {
  return (
    <button
      onClick={onClick}
      className={`w-full text-left rounded-lg border p-3 transition-colors ${selected ? "border-[var(--color-brand-green)] bg-[var(--color-brand-green-soft)]" : "border-[var(--color-border)] bg-[var(--color-surface)] hover:border-[var(--color-brand-green)]/40"}`}
    >
      <div className="flex items-center justify-between gap-2">
        <span className="font-mono text-xs font-bold">{job.id}</span>
        {job.decision && <span className={`text-[10px] font-mono px-1.5 py-0.5 rounded border ${priorityTone(job.decision.priority)}`}>{job.decision.priority}</span>}
      </div>
      <p className="text-xs text-[var(--color-content-primary)] mt-1 line-clamp-2">{job.understanding?.issue || job.raw_signal}</p>
      <p className="text-[10px] font-mono text-[var(--color-content-secondary)] mt-1">{job.stage_label}</p>
    </button>
  )
}

function JobDetail({ job, onChanged }: { job: LifecycleIncident; onChanged: () => void }) {
  const taskId = job.task?.id || ""
  const [eta, setEta] = useState(30)
  const [etaNote, setEtaNote] = useState("")
  const [note, setNote] = useState("")
  const [proof, setProof] = useState<string | null>(null)
  const [busy, setBusy] = useState<string | null>(null)
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null)
  const fileRef = useRef<HTMLInputElement>(null)

  const run = async (label: string, fn: () => Promise<unknown>, okText: string) => {
    setBusy(label)
    setMsg(null)
    try {
      await fn()
      setMsg({ ok: true, text: okText })
      onChanged()
    } catch (e) {
      setMsg({ ok: false, text: (e as Error)?.message || "Action failed" })
    } finally {
      setBusy(null)
    }
  }

  const photos = job.evidence.filter((e) => e.type === "PHOTO")
  const reworkNeeded = job.verification?.result === "REWORK_REQUIRED"
  const contradictions = job.evidence.flatMap((e) => e.analysis?.contradictions || [])
  const before = job.attachments.find((a) => a.kind === "PHOTO")
  const etaText = formatEta(job)

  const submitProof = () =>
    run("proof", async () => {
      if (proof) await LifecycleApi.uploadProofPhoto(taskId, proof)
      if (note.trim()) await LifecycleApi.addNote(taskId, note.trim())
      setProof(null)
      setNote("")
      if (fileRef.current) fileRef.current.value = ""
    }, "Proof uploaded and checked against the reported problem.")

  return (
    <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-5 rounded-xl space-y-5">
      <div className="space-y-2">
        <div className="flex flex-wrap items-center gap-2">
          <span className="font-mono text-sm font-bold">{job.id}</span>
          {job.decision && <span className={`text-[10px] font-mono px-2 py-0.5 rounded border ${priorityTone(job.decision.priority)}`}>{job.decision.priority}</span>}
          {job.recurrence_count > 0 && <span className="text-[10px] font-mono px-2 py-0.5 rounded border bg-amber-50 border-amber-300 text-amber-800">Recurring · fixed {job.recurrence_count}× before</span>}
        </div>
        <h2 className="text-lg font-semibold text-[var(--color-content-primary)]">{job.understanding?.issue || "Reported problem"}</h2>
        <p className="text-sm text-[var(--color-content-secondary)]">{job.raw_signal}</p>
        <div className="flex flex-wrap gap-x-4 gap-y-1 text-xs text-[var(--color-content-secondary)]">
          {job.location && <span className="flex items-center gap-1"><MapPin className="h-3.5 w-3.5" /> {job.location}</span>}
          {job.reporter_name && <span>Reported by {job.reporter_name}</span>}
          {etaText && <span className="flex items-center gap-1 text-amber-800"><Clock className="h-3.5 w-3.5" /> {etaText}</span>}
        </div>
      </div>

      <StageTracker stage={job.stage} />

      {before && (
        <div>
          <p className="text-[10px] font-mono uppercase text-[var(--color-content-secondary)] mb-1">Reporter&apos;s photo</p>
          {/* eslint-disable-next-line @next/next/no-img-element */}
          <img src={fileUrl(before.url)} alt="Reported problem" className="h-40 rounded-md border border-[var(--color-border)] object-cover" />
          {before.analysis?.description && <p className="text-xs text-[var(--color-content-secondary)] mt-1">{before.analysis.description}</p>}
        </div>
      )}

      {job.similar_fixes && job.similar_fixes.length > 0 && (
        <div className="rounded-lg border border-[var(--color-border)] bg-[var(--color-soft-surface)] p-3">
          <p className="text-[10px] font-mono uppercase text-[var(--color-content-secondary)] flex items-center gap-1.5 mb-1.5"><History className="h-3.5 w-3.5" /> Learned from past fixes</p>
          <ul className="space-y-1 text-xs">
            {job.similar_fixes.slice(0, 3).map((f) => (
              <li key={f.incident_id}>{f.same_asset ? <b>Same asset: </b> : null}{f.summary} <span className="text-[var(--color-content-muted)] font-mono">({f.incident_id})</span></li>
            ))}
          </ul>
        </div>
      )}

      {msg && <div className={`p-3 rounded-lg text-sm ${msg.ok ? "bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)]" : "bg-red-50 text-red-700 border border-red-200"}`}>{msg.text}</div>}

      {/* Stage actions */}
      {job.stage === "DISPATCHED" && (
        <div className="rounded-lg border border-[var(--color-border)] p-4 space-y-3">
          <p className="text-sm font-medium">Accept this job and tell the reporter when you&apos;ll arrive</p>
          <div className="flex flex-wrap gap-2" role="radiogroup" aria-label="Arrival time">
            {ETA_OPTIONS.map((m) => (
              <button key={m} type="button" role="radio" aria-checked={eta === m} onClick={() => setEta(m)}
                className={`px-3 py-1.5 rounded-full text-xs border ${eta === m ? "bg-[var(--color-content-primary)] text-white border-transparent" : "border-[var(--color-border)]"}`}>
                {m < 60 ? `${m} min` : `${m / 60} hr`}
              </button>
            ))}
          </div>
          <input value={etaNote} onChange={(e) => setEtaNote(e.target.value)} placeholder="Optional note for the reporter (e.g. bringing a spare pump)"
            className="w-full bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg px-3 py-2 text-sm" />
          <Button disabled={!!busy} onClick={() => run("accept", () => LifecycleApi.accept(taskId, eta, etaNote.trim() || undefined), "Accepted. The reporter can now see you're on the way.")}
            className="bg-[var(--color-content-primary)] text-white">
            {busy === "accept" ? <Loader2 className="h-4 w-4 animate-spin mr-2" /> : <CheckCircle2 className="h-4 w-4 mr-2" />} Accept job
          </Button>
        </div>
      )}

      {job.stage === "ACCEPTED" && (
        <Button disabled={!!busy} onClick={() => run("start", () => LifecycleApi.start(taskId), "Work started.")} className="bg-[var(--color-content-primary)] text-white">
          {busy === "start" ? <Loader2 className="h-4 w-4 animate-spin mr-2" /> : <Play className="h-4 w-4 mr-2" />} I&apos;ve arrived, start work
        </Button>
      )}

      {job.stage === "IN_PROGRESS" && (
        <div className="rounded-lg border border-[var(--color-border)] p-4 space-y-3">
          {reworkNeeded && (
            <div className="p-3 rounded-lg bg-amber-50 border border-amber-200 text-sm text-amber-900">
              <p className="font-medium flex items-center gap-1.5"><AlertTriangle className="h-4 w-4" /> Rework requested</p>
              {job.verification?.comments && <p className="text-xs mt-1">{job.verification.comments}</p>}
              {contradictions.length > 0 && <ul className="text-xs mt-1 list-disc pl-4">{contradictions.map((c, i) => <li key={i}>{c}</li>)}</ul>}
            </div>
          )}
          <p className="text-sm font-medium">Proof of fix</p>
          <input ref={fileRef} type="file" accept="image/*" capture="environment" className="hidden"
            onChange={async (e) => { const f = e.target.files?.[0]; if (f) setProof(await imageFileToJpegDataUrl(f)) }} />
          {proof ? (
            <div className="relative inline-block">
              {/* eslint-disable-next-line @next/next/no-img-element */}
              <img src={proof} alt="Proof preview" className="h-40 rounded-md border border-[var(--color-border)] object-cover" />
              <button type="button" onClick={() => setProof(null)} className="absolute top-1 right-1 rounded-full bg-black/70 p-1 text-white" aria-label="Remove photo"><X className="h-3.5 w-3.5" /></button>
            </div>
          ) : (
            <Button type="button" variant="outline" onClick={() => fileRef.current?.click()}><Camera className="h-4 w-4 mr-2" /> Take proof photo</Button>
          )}
          <textarea rows={2} value={note} onChange={(e) => setNote(e.target.value)} placeholder="What did you fix? (e.g. cleared blocked condensate drain, tested 20 min, area dry)"
            className="w-full bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg p-3 text-sm" />
          <div className="flex flex-wrap gap-2">
            <Button disabled={!!busy || (!proof && !note.trim())} onClick={submitProof} variant="outline">
              {busy === "proof" ? <Loader2 className="h-4 w-4 animate-spin mr-2" /> : <Send className="h-4 w-4 mr-2" />} Upload proof
            </Button>
            <Button disabled={!!busy || photos.length === 0} onClick={() => run("complete", () => LifecycleApi.complete(taskId), "Marked as fixed. Sent for verification.")}
              className="bg-[var(--color-content-primary)] text-white" title={photos.length === 0 ? "Upload a proof photo first" : undefined}>
              {busy === "complete" ? <Loader2 className="h-4 w-4 animate-spin mr-2" /> : <CheckCircle2 className="h-4 w-4 mr-2" />} Mark as fixed
            </Button>
          </div>
          {photos.length === 0 && <p className="text-xs text-[var(--color-content-muted)]">A proof photo is required before you can mark the job fixed.</p>}
        </div>
      )}

      {job.stage === "AWAITING_VERIFICATION" && (
        <div className={`p-3 rounded-lg text-sm ${reworkNeeded ? "bg-amber-50 border border-amber-200 text-amber-900" : "bg-blue-50 border border-blue-200 text-blue-900"}`}>
          {reworkNeeded ? (
            <>
              <p className="font-medium">The proof check found problems; a supervisor will likely send this back.</p>
              <ul className="text-xs mt-1 list-disc pl-4">{contradictions.map((c, i) => <li key={i}>{c}</li>)}</ul>
            </>
          ) : "Waiting for verification by an admin or supervisor."}
        </div>
      )}

      {job.stage === "RESOLVED" && (
        <div className="p-3 rounded-lg bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] text-sm flex items-center gap-2"><CheckCircle2 className="h-4 w-4" /> Verified and closed.</div>
      )}

      {photos.length > 0 && (
        <div>
          <p className="text-[10px] font-mono uppercase text-[var(--color-content-secondary)] mb-1">Your proof</p>
          <div className="flex gap-3 overflow-x-auto">
            {photos.map((p) => (
              <figure key={p.id} className="shrink-0 w-40">
                {/* eslint-disable-next-line @next/next/no-img-element */}
                <img src={fileUrl(p.url)} alt="Proof" className="h-28 w-40 object-cover rounded-md border border-[var(--color-border)]" />
                {p.analysis && (
                  <figcaption className="text-[10px] mt-1 text-[var(--color-content-secondary)]">
                    <span className="inline-flex items-center gap-1 font-mono"><Sparkles className="h-3 w-3" /> {p.analysis.provider === "google_gemini" ? "AI checked" : "Needs reviewer"}</span>
                    {p.analysis.contradictions.length > 0 && <span className="block text-amber-800">{p.analysis.contradictions[0]}</span>}
                  </figcaption>
                )}
              </figure>
            ))}
          </div>
        </div>
      )}
    </Card>
  )
}
