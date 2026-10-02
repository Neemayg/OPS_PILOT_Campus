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
      <div className="min-h-screen bg-slate-950 text-slate-100 flex flex-col justify-center items-center p-6">
        <Card className="max-w-xl w-full bg-slate-900 border-slate-800 p-8 text-center space-y-6">
          <div className="p-3 bg-emerald-500/10 text-emerald-400 rounded-full w-14 h-14 mx-auto flex items-center justify-center border border-emerald-500/30">
            <CheckCircle2 className="h-8 w-8" />
          </div>
          <div>
            <Badge className="bg-emerald-600 text-white font-mono mb-2">REPORT_RECEIVED</Badge>
            <h1 className="text-2xl font-bold text-white">Your issue has been submitted</h1>
            <p className="text-xs text-slate-400 font-mono mt-1">Tracking ID: <span className="text-indigo-400 font-bold">{submittedId}</span></p>
          </div>

          {/* Simple Reporter Status Progress Bar */}
          <div className="bg-slate-950 p-4 rounded-lg border border-slate-800 text-left space-y-3">
            <p className="text-xs text-slate-400 font-mono">STATUS TIMELINE</p>
            <div className="flex items-center justify-between text-xs font-mono">
              <span className="text-emerald-400 font-bold">1. Received</span>
              <span className="text-slate-600">→</span>
              <span className="text-slate-500">2. Under Review</span>
              <span className="text-slate-600">→</span>
              <span className="text-slate-500">3. Assigned</span>
              <span className="text-slate-600">→</span>
              <span className="text-slate-500">4. Resolved</span>
            </div>
          </div>

          <div className="flex gap-3">
            <Button
              onClick={() => router.push("/app/reporter")}
              className="w-full bg-indigo-600 hover:bg-indigo-500 text-white text-sm"
            >
              View My Reports
            </Button>
          </div>
        </Card>
      </div>
    )
  }

  return (
    <div className="min-h-screen bg-slate-950 text-slate-100 p-6">
      <div className="max-w-3xl mx-auto space-y-6">
        <Link href="/app/reporter" className="inline-flex items-center gap-2 text-xs font-mono text-slate-400 hover:text-white">
          <ArrowLeft className="h-4 w-4" />
          Back to Reporter Dashboard
        </Link>

        <div>
          <Badge className="bg-indigo-600 text-white font-mono text-[10px] mb-1">ISSUE INTAKE</Badge>
          <h1 className="text-2xl font-bold text-white">Report a Facility Problem</h1>
          <p className="text-xs text-slate-400">Describe the issue and provide location details for rapid operational response.</p>
        </div>

        {error && (
          <div className="p-4 bg-red-500/10 border border-red-500/30 rounded-lg text-red-400 text-xs">
            {error}
          </div>
        )}

        <Card className="bg-slate-900 border-slate-800 p-6">
          <form onSubmit={handleSubmit} className="space-y-5">
            <div>
              <label className="block text-xs font-mono text-slate-300 mb-1">WHAT IS WRONG? *</label>
              <textarea
                rows={3}
                placeholder="e.g. Water is leaking from the AC unit in Block B Room 204 onto the desk."
                value={problemDescription}
                onChange={(e) => setProblemDescription(e.target.value)}
                className="w-full bg-slate-950 border border-slate-800 rounded-lg p-3 text-sm text-slate-100 focus:outline-none focus:border-indigo-500"
              />
            </div>

            <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
              <div>
                <label className="block text-xs font-mono text-slate-300 mb-1">BUILDING</label>
                <input
                  type="text"
                  value={building}
                  onChange={(e) => setBuilding(e.target.value)}
                  className="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-sm text-slate-100 focus:outline-none focus:border-indigo-500"
                />
              </div>
              <div>
                <label className="block text-xs font-mono text-slate-300 mb-1">ROOM / AREA</label>
                <input
                  type="text"
                  value={room}
                  onChange={(e) => setRoom(e.target.value)}
                  className="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-sm text-slate-100 focus:outline-none focus:border-indigo-500"
                />
              </div>
            </div>

            <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
              <div>
                <label className="block text-xs font-mono text-slate-300 mb-1">OPTIONAL ASSET ID / TAG</label>
                <input
                  type="text"
                  value={assetId}
                  onChange={(e) => setAssetId(e.target.value)}
                  className="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-sm text-slate-100 focus:outline-none focus:border-indigo-500"
                />
              </div>
              <div>
                <label className="block text-xs font-mono text-slate-300 mb-1">PERCEIVED URGENCY</label>
                <select
                  value={urgency}
                  onChange={(e) => setUrgency(e.target.value)}
                  className="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-sm text-slate-100 focus:outline-none focus:border-indigo-500"
                >
                  <option value="LOW">Low (Minor inconvenience)</option>
                  <option value="MEDIUM">Medium (Needs attention today)</option>
                  <option value="HIGH">High (Active leak / electrical hazard)</option>
                </select>
              </div>
            </div>

            <div>
              <label className="block text-xs font-mono text-slate-300 mb-1">ATTACH PHOTOS / EVIDENCE</label>
              <div className="border-2 border-dashed border-slate-800 rounded-lg p-6 text-center bg-slate-950 hover:border-slate-700 cursor-pointer">
                <Upload className="h-6 w-6 text-slate-500 mx-auto mb-2" />
                <p className="text-xs text-slate-400">Click or drag photos / video / voice notes here</p>
                <p className="text-[10px] text-slate-600 mt-1">Supports PNG, JPG, MP4, MP3 (Max 25MB)</p>
              </div>
            </div>

            <Button
              type="submit"
              disabled={submitting}
              className="w-full bg-indigo-600 hover:bg-indigo-500 text-white font-medium py-2.5 rounded-lg text-sm"
            >
              {submitting ? "Submitting Issue..." : "Submit Incident Report"}
            </Button>
          </form>
        </Card>
      </div>
    </div>
  )
}
