"use client"

import { useState } from "react"
import { useRouter } from "next/navigation"
import Link from "next/link"
import { Card, CardContent } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { ArrowLeft, CheckCircle2, Upload, AlertCircle } from "lucide-react"
import { IncidentApi } from "@/domain/api/client"

export default function IssueReportFormPage() {
  const router = useRouter()
  const [problemDescription, setProblemDescription] = useState("")
  const [building, setBuilding] = useState("Science Complex Block B")
  const [room, setRoom] = useState("Room 204")
  const [assetId, setAssetId] = useState("AC-204")
  const [urgency, setUrgency] = useState("HIGH")
  const [contactPref, setContactPref] = useState("EMAIL")
  const [submitting, setSubmitting] = useState(false)
  const [submittedId, setSubmittedId] = useState<string | null>(null)
  const [error, setError] = useState<string | null>(null)

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    if (!problemDescription.trim()) {
      setError("Please describe what is wrong.")
      return
    }

    setSubmitting(true)
    setError(null)

    try {
      const fullSignal = `${problemDescription} in ${building}, ${room}. Asset: ${assetId}. Urgency: ${urgency}`
      const res = await IncidentApi.createIncident({
        raw_signal: fullSignal,
        reporter_id: "reporter-teacher",
        location_id: `${building} - ${room}`,
        asset_id: assetId,
      })

      const trackingId = res.id.startsWith("OP-") ? res.id : `OPS-2026-${res.id}`
      setSubmittedId(trackingId)
    } catch (err: any) {
      setError(err.message || "Failed to submit report.")
    } finally {
      setSubmitting(false)
    }
  }

  if (submittedId) {
    return (
      <div className="max-w-xl mx-auto py-12 px-4 text-center space-y-6">
        <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-8 text-center space-y-6 rounded-xl shadow-xs">
          <div className="p-3 bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] rounded-full w-14 h-14 mx-auto flex items-center justify-center border border-[var(--color-brand-green)]/20">
            <CheckCircle2 className="h-8 w-8" />
          </div>
          <div>
            <span className="inline-flex items-center px-2.5 py-0.5 rounded-full text-[10px] font-mono font-medium bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] border border-[var(--color-brand-green)]/20 mb-2">REPORT_RECEIVED</span>
            <h1 className="text-2xl font-bold tracking-tight text-[var(--color-content-primary)]">Your issue has been submitted</h1>
            <p className="text-xs text-[var(--color-content-secondary)] font-mono mt-1">Tracking ID: <span className="text-[var(--color-brand-green-dark)] font-bold">{submittedId}</span></p>
          </div>

          {/* Simple Reporter Status Progress Bar */}
          <div className="bg-[var(--color-soft-surface)] p-4 rounded-lg border border-[var(--color-border)] text-left space-y-3">
            <p className="text-xs text-[var(--color-content-secondary)] font-mono font-medium">STATUS TIMELINE</p>
            <div className="flex items-center justify-between text-xs font-mono">
              <span className="text-[var(--color-brand-green-dark)] font-bold">1. Received</span>
              <span className="text-[var(--color-content-muted)]">→</span>
              <span className="text-[var(--color-content-secondary)]">2. Under Review</span>
              <span className="text-[var(--color-content-muted)]">→</span>
              <span className="text-[var(--color-content-secondary)]">3. Assigned</span>
              <span className="text-[var(--color-content-muted)]">→</span>
              <span className="text-[var(--color-content-secondary)]">4. Resolved</span>
            </div>
          </div>

          <div className="flex gap-3">
            <Button
              onClick={() => router.push("/app/reporter")}
              className="w-full bg-[var(--color-content-primary)] hover:bg-black text-white text-sm py-2.5 rounded-lg font-medium"
            >
              View My Reports
            </Button>
          </div>
        </Card>
      </div>
    )
  }

  return (
    <div className="max-w-3xl mx-auto space-y-6">
      <Link href="/app/reporter" className="inline-flex items-center gap-2 text-xs font-mono text-[var(--color-content-secondary)] hover:text-[var(--color-content-primary)] transition-colors">
        <ArrowLeft className="h-4 w-4" />
        Back to Reporter Dashboard
      </Link>

      <div>
        <span className="inline-flex items-center px-2.5 py-0.5 rounded-full text-[10px] font-mono font-medium bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] border border-[var(--color-brand-green)]/20 mb-1">ISSUE INTAKE</span>
        <h1 className="text-2xl font-bold tracking-tight text-[var(--color-content-primary)]">Report a Facility Problem</h1>
        <p className="text-xs text-[var(--color-content-secondary)] mt-0.5">Describe the issue and provide location details for rapid operational response.</p>
      </div>

      {error && (
        <div className="p-4 bg-red-50 border border-red-200 rounded-lg text-red-700 text-xs font-medium">
          {error}
        </div>
      )}

      <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-6 rounded-xl shadow-xs">
        <form onSubmit={handleSubmit} className="space-y-5">
          <div>
            <label className="block text-xs font-mono text-[var(--color-content-primary)] font-medium mb-1">WHAT IS WRONG? *</label>
            <textarea
              rows={3}
              placeholder="e.g. Water is leaking from the AC unit in Block B Room 204 onto the desk."
              value={problemDescription}
              onChange={(e) => setProblemDescription(e.target.value)}
              className="w-full bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg p-3 text-sm text-[var(--color-content-primary)] focus:outline-none focus:border-[var(--color-brand-green)]"
            />
          </div>

          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div>
              <label className="block text-xs font-mono text-[var(--color-content-primary)] font-medium mb-1">BUILDING</label>
              <input
                type="text"
                value={building}
                onChange={(e) => setBuilding(e.target.value)}
                className="w-full bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg px-3 py-2 text-sm text-[var(--color-content-primary)] focus:outline-none focus:border-[var(--color-brand-green)]"
              />
            </div>
            <div>
              <label className="block text-xs font-mono text-[var(--color-content-primary)] font-medium mb-1">ROOM / AREA</label>
              <input
                type="text"
                value={room}
                onChange={(e) => setRoom(e.target.value)}
                className="w-full bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg px-3 py-2 text-sm text-[var(--color-content-primary)] focus:outline-none focus:border-[var(--color-brand-green)]"
              />
            </div>
          </div>

          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div>
              <label className="block text-xs font-mono text-[var(--color-content-primary)] font-medium mb-1">OPTIONAL ASSET ID / TAG</label>
              <input
                type="text"
                value={assetId}
                onChange={(e) => setAssetId(e.target.value)}
                className="w-full bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg px-3 py-2 text-sm text-[var(--color-content-primary)] focus:outline-none focus:border-[var(--color-brand-green)]"
              />
            </div>
            <div>
              <label className="block text-xs font-mono text-[var(--color-content-primary)] font-medium mb-1">PERCEIVED URGENCY</label>
              <select
                value={urgency}
                onChange={(e) => setUrgency(e.target.value)}
                className="w-full bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg px-3 py-2 text-sm text-[var(--color-content-primary)] focus:outline-none focus:border-[var(--color-brand-green)]"
              >
                <option value="LOW">Low (Minor inconvenience)</option>
                <option value="MEDIUM">Medium (Needs attention today)</option>
                <option value="HIGH">High (Active leak / electrical hazard)</option>
              </select>
            </div>
          </div>

          <div>
            <label className="block text-xs font-mono text-[var(--color-content-primary)] font-medium mb-1">ATTACH PHOTOS / EVIDENCE</label>
            <div className="border-2 border-dashed border-[var(--color-border)] rounded-lg p-6 text-center bg-[var(--color-soft-surface)] hover:border-[var(--color-brand-green)] cursor-pointer transition-colors">
              <Upload className="h-6 w-6 text-[var(--color-content-secondary)] mx-auto mb-2" />
              <p className="text-xs text-[var(--color-content-secondary)] font-medium">Click or drag photos / video / voice notes here</p>
              <p className="text-[10px] text-[var(--color-content-muted)] mt-1">Supports PNG, JPG, MP4, MP3 (Max 25MB)</p>
            </div>
          </div>

          <Button
            type="submit"
            disabled={submitting}
            className="w-full bg-[var(--color-content-primary)] hover:bg-black text-white font-medium py-2.5 rounded-lg text-sm transition-colors"
          >
            {submitting ? "Submitting Issue..." : "Submit Incident Report"}
          </Button>
        </form>
      </Card>
    </div>
  )
}
