"use client"

import { useRef, useState } from "react"
import { useRouter } from "next/navigation"
import Link from "next/link"
import { Card } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { ArrowLeft, CheckCircle2, Camera, Mic, Square, Loader2, X, Sparkles, AlertTriangle, ImageIcon } from "lucide-react"
import {
  LifecycleApi,
  ImageAnalysis,
  PipelineStep,
  LifecycleIncident,
  imageFileToJpegDataUrl,
} from "@/domain/api/client"
import { useVoiceDictation } from "@/components/lifecycle/useVoiceDictation"
import { StageTracker, priorityTone } from "@/components/lifecycle/StageTracker"

const LANGS = [
  { id: "en-IN", label: "English" },
  { id: "hi-IN", label: "Hindi / Hinglish" },
]

export default function ReportProblemPage() {
  const router = useRouter()
  const [description, setDescription] = useState("")
  const [voiceText, setVoiceText] = useState("")
  const [location, setLocation] = useState("")
  const [asset, setAsset] = useState("")
  const [urgency, setUrgency] = useState("NORMAL")
  const [lang, setLang] = useState("en-IN")

  const [photo, setPhoto] = useState<string | null>(null)
  const [analysis, setAnalysis] = useState<ImageAnalysis | null>(null)
  const [analyzing, setAnalyzing] = useState(false)
  const fileRef = useRef<HTMLInputElement>(null)

  const [submitting, setSubmitting] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [result, setResult] = useState<{ id: string; steps: PipelineStep[]; tracking: LifecycleIncident } | null>(null)

  const voice = useVoiceDictation(lang, (text) => {
    setVoiceText((v) => (v ? `${v} ${text}` : text))
    setDescription((d) => (d ? `${d} ${text}` : text))
  })

  const onPhoto = async (file?: File) => {
    if (!file) return
    setError(null)
    setAnalysis(null)
    try {
      const dataUrl = await imageFileToJpegDataUrl(file)
      setPhoto(dataUrl)
      setAnalyzing(true)
      const a = await LifecycleApi.analyzeImage(dataUrl, description)
      setAnalysis(a)
      if (a.provider === "google_gemini") {
        if (!description.trim() && a.description) setDescription(a.description)
        if (!location.trim() && a.location_hint) setLocation(a.location_hint)
        if (!asset.trim() && a.asset_tag) setAsset(a.asset_tag)
        if (a.hazards && a.hazards.length > 0) setUrgency("HIGH")
      }
    } catch (e) {
      setError((e as Error)?.message || "Could not read the photo")
    } finally {
      setAnalyzing(false)
    }
  }

  const removePhoto = () => {
    setPhoto(null)
    setAnalysis(null)
    if (fileRef.current) fileRef.current.value = ""
  }

  const submit = async (e: React.FormEvent) => {
    e.preventDefault()
    if (!description.trim() && !voiceText.trim() && !photo) {
      setError("Describe the problem, use the microphone, or add a photo.")
      return
    }
    voice.stop()
    setSubmitting(true)
    setError(null)
    try {
      const res = await LifecycleApi.submitReport({
        description: description.trim(),
        voice_transcript: voiceText.trim() || undefined,
        location_text: location.trim() || undefined,
        asset_text: asset.trim() || undefined,
        urgency,
        photo_base64: photo || undefined,
        photo_mime: photo ? "image/jpeg" : undefined,
        photo_analysis: analysis,
      })
      setResult({ id: res.incident_id, steps: res.pipeline, tracking: res.tracking })
    } catch (err) {
      setError((err as Error)?.message || "Failed to submit report.")
    } finally {
      setSubmitting(false)
    }
  }

  if (result) {
    const t = result.tracking
    return (
      <div className="max-w-2xl mx-auto py-6 space-y-5">
        <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-6 rounded-xl space-y-5">
          <div className="flex items-start gap-3">
            <div className="p-2.5 bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] rounded-full">
              <CheckCircle2 className="h-6 w-6" />
            </div>
            <div>
              <h1 className="text-xl font-bold text-[var(--color-content-primary)]">Report submitted</h1>
              <p className="text-xs font-mono text-[var(--color-content-secondary)] mt-0.5">
                Tracking ID <span className="font-bold text-[var(--color-brand-green-dark)]">{result.id}</span>
              </p>
            </div>
          </div>

          <StageTracker stage={t.stage} />
          <p className="text-sm text-[var(--color-content-primary)]">{t.stage_label}</p>

          <div className="rounded-lg border border-[var(--color-border)] bg-[var(--color-soft-surface)] p-4 space-y-2">
            <p className="text-[10px] font-mono font-bold text-[var(--color-content-secondary)] uppercase flex items-center gap-1.5">
              <Sparkles className="h-3.5 w-3.5" /> What OpsPilot understood
            </p>
            <div className="flex flex-wrap gap-2 text-xs">
              {t.understanding?.issue && <span className="px-2 py-0.5 rounded border bg-[var(--color-surface)] border-[var(--color-border)]">{t.understanding.issue}</span>}
              {t.decision && <span className="px-2 py-0.5 rounded border bg-[var(--color-surface)] border-[var(--color-border)]">Team: {t.decision.routing.replace("_", " ")}</span>}
              {t.decision && <span className={`px-2 py-0.5 rounded border ${priorityTone(t.decision.priority)}`}>{t.decision.priority} priority</span>}
              {t.understanding?.language && <span className="px-2 py-0.5 rounded border bg-[var(--color-surface)] border-[var(--color-border)]">{t.understanding.language}</span>}
            </div>
            {t.recurrence_count > 0 && (
              <p className="text-xs text-amber-800">This location/asset has been fixed {t.recurrence_count} time(s) before. The team has been told it is recurring.</p>
            )}
            <ul className="text-[11px] font-mono text-[var(--color-content-secondary)] space-y-0.5 pt-1">
              {result.steps.map((s) => (
                <li key={s.step} className={s.ok ? "" : "text-amber-700"}>
                  {s.ok ? "✓" : "•"} {s.step}{s.ok ? "" : `: ${s.detail ?? ""}`}
                </li>
              ))}
            </ul>
          </div>

          <div className="flex gap-3">
            <Button onClick={() => router.push("/app/reporter")} className="flex-1 bg-[var(--color-content-primary)] text-white">
              Track my reports
            </Button>
            <Button variant="outline" onClick={() => { setResult(null); setDescription(""); setVoiceText(""); removePhoto() }}>
              Report another
            </Button>
          </div>
        </Card>
      </div>
    )
  }

  const listening = voice.mode === "listening" || voice.mode === "recording"

  return (
    <div className="max-w-3xl mx-auto space-y-5">
      <Link href="/app/reporter" className="inline-flex items-center gap-2 text-xs font-mono text-[var(--color-content-secondary)] hover:text-[var(--color-content-primary)]">
        <ArrowLeft className="h-4 w-4" /> Back to my reports
      </Link>

      <div>
        <h1 className="text-2xl font-bold tracking-tight text-[var(--color-content-primary)]">Report a problem</h1>
        <p className="text-sm text-[var(--color-content-secondary)] mt-0.5">Speak, type or snap a photo. OpsPilot works out the team, priority and next step automatically.</p>
      </div>

      {error && <div className="p-3 bg-red-50 border border-red-200 rounded-lg text-red-700 text-sm">{error}</div>}

      <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-5 sm:p-6 rounded-xl">
        <form onSubmit={submit} className="space-y-5">
          {/* Voice */}
          <div className="rounded-lg border border-[var(--color-border)] bg-[var(--color-soft-surface)] p-4">
            <div className="flex flex-wrap items-center gap-3">
              <button
                type="button"
                onClick={listening ? voice.stop : voice.start}
                disabled={voice.mode === "transcribing"}
                className={`inline-flex items-center gap-2 rounded-full px-4 py-2 text-sm font-medium text-white transition-colors ${listening ? "bg-red-600 hover:bg-red-700" : "bg-[var(--color-content-primary)] hover:bg-black"} disabled:opacity-60`}
                aria-pressed={listening}
              >
                {voice.mode === "transcribing" ? <Loader2 className="h-4 w-4 animate-spin" /> : listening ? <Square className="h-4 w-4" /> : <Mic className="h-4 w-4" />}
                {voice.mode === "transcribing" ? "Transcribing…" : listening ? "Stop" : "Speak your report"}
              </button>
              <select
                value={lang}
                onChange={(e) => setLang(e.target.value)}
                disabled={listening}
                className="bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg px-2 py-1.5 text-xs"
                aria-label="Speech language"
              >
                {LANGS.map((l) => <option key={l.id} value={l.id}>{l.label}</option>)}
              </select>
              {listening && (
                <span className="inline-flex items-center gap-1.5 text-xs text-red-700 font-mono">
                  <span className="h-2 w-2 rounded-full bg-red-600 animate-pulse" />
                  {voice.mode === "recording" ? "Recording…" : "Listening…"}
                </span>
              )}
            </div>
            {voice.interim && <p className="mt-2 text-sm italic text-[var(--color-content-secondary)]">{voice.interim}</p>}
            {voice.error && <p className="mt-2 text-xs text-amber-800">{voice.error}</p>}
            {!voice.liveSupported && !voice.error && (
              <p className="mt-2 text-[11px] text-[var(--color-content-muted)]">This browser has no live dictation; your voice note will be recorded and transcribed on the server.</p>
            )}
          </div>

          {/* Description */}
          <div>
            <label htmlFor="desc" className="block text-xs font-mono font-medium mb-1 text-[var(--color-content-primary)]">WHAT IS WRONG?</label>
            <textarea
              id="desc"
              rows={4}
              placeholder="e.g. Room 204 ka AC leak kar raha hai, paani desk pe gir raha hai"
              value={description}
              onChange={(e) => setDescription(e.target.value)}
              className="w-full bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg p-3 text-sm focus:outline-none focus:border-[var(--color-brand-green)]"
            />
          </div>

          {/* Photo */}
          <div>
            <span className="block text-xs font-mono font-medium mb-1 text-[var(--color-content-primary)]">PHOTO</span>
            <input
              ref={fileRef}
              type="file"
              accept="image/*"
              capture="environment"
              className="hidden"
              onChange={(e) => onPhoto(e.target.files?.[0])}
            />
            {!photo ? (
              <button
                type="button"
                onClick={() => fileRef.current?.click()}
                className="w-full border-2 border-dashed border-[var(--color-border)] rounded-lg p-6 text-center bg-[var(--color-soft-surface)] hover:border-[var(--color-brand-green)] transition-colors"
              >
                <Camera className="h-6 w-6 mx-auto mb-2 text-[var(--color-content-secondary)]" />
                <span className="text-sm font-medium text-[var(--color-content-primary)]">Take or upload a photo</span>
                <span className="block text-[11px] text-[var(--color-content-muted)] mt-1">OpsPilot reads what it shows, plus any room numbers or asset tags</span>
              </button>
            ) : (
              <div className="flex flex-col sm:flex-row gap-4 rounded-lg border border-[var(--color-border)] p-3">
                <div className="relative shrink-0">
                  {/* eslint-disable-next-line @next/next/no-img-element */}
                  <img src={photo} alt="Problem photo" className="h-36 w-full sm:w-48 object-cover rounded-md" />
                  <button type="button" onClick={removePhoto} className="absolute top-1 right-1 rounded-full bg-black/70 p-1 text-white" aria-label="Remove photo">
                    <X className="h-3.5 w-3.5" />
                  </button>
                </div>
                <div className="flex-1 text-sm space-y-1.5">
                  {analyzing ? (
                    <p className="flex items-center gap-2 text-[var(--color-content-secondary)]"><Loader2 className="h-4 w-4 animate-spin" /> Reading photo…</p>
                  ) : analysis?.provider === "google_gemini" ? (
                    <>
                      <p className="text-[10px] font-mono font-bold text-[var(--color-brand-green-dark)] uppercase flex items-center gap-1"><Sparkles className="h-3 w-3" /> Read from photo</p>
                      {analysis.description && <p className="text-[var(--color-content-primary)]">{analysis.description}</p>}
                      {analysis.detected_text && <p className="text-xs font-mono text-[var(--color-content-secondary)]">Text: {analysis.detected_text}</p>}
                      {analysis.hazards && analysis.hazards.length > 0 && (
                        <p className="text-xs text-red-700 flex items-center gap-1"><AlertTriangle className="h-3.5 w-3.5" /> {analysis.hazards.join(", ")}</p>
                      )}
                    </>
                  ) : analysis ? (
                    <p className="text-xs text-amber-800 flex items-start gap-1.5"><ImageIcon className="h-4 w-4 shrink-0" /> {analysis.message}</p>
                  ) : null}
                </div>
              </div>
            )}
          </div>

          <div className="grid grid-cols-1 sm:grid-cols-3 gap-4">
            <div className="sm:col-span-2">
              <label htmlFor="loc" className="block text-xs font-mono font-medium mb-1">WHERE?</label>
              <input id="loc" value={location} onChange={(e) => setLocation(e.target.value)} placeholder="e.g. Science Block B, Room 204"
                className="w-full bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg px-3 py-2 text-sm focus:outline-none focus:border-[var(--color-brand-green)]" />
            </div>
            <div>
              <label htmlFor="urg" className="block text-xs font-mono font-medium mb-1">URGENCY</label>
              <select id="urg" value={urgency} onChange={(e) => setUrgency(e.target.value)}
                className="w-full bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg px-3 py-2 text-sm">
                <option value="LOW">Low</option>
                <option value="NORMAL">Normal</option>
                <option value="HIGH">Urgent / unsafe</option>
              </select>
            </div>
          </div>
          <div>
            <label htmlFor="asset" className="block text-xs font-mono font-medium mb-1">EQUIPMENT / ASSET TAG (optional)</label>
            <input id="asset" value={asset} onChange={(e) => setAsset(e.target.value)} placeholder="e.g. AC-204"
              className="w-full bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg px-3 py-2 text-sm focus:outline-none focus:border-[var(--color-brand-green)]" />
          </div>

          <Button type="submit" disabled={submitting || analyzing || voice.mode === "transcribing"} className="w-full bg-[var(--color-content-primary)] hover:bg-black text-white py-2.5">
            {submitting ? <><Loader2 className="h-4 w-4 animate-spin mr-2" /> Submitting & analysing…</> : "Submit report"}
          </Button>
        </form>
      </Card>
    </div>
  )
}
