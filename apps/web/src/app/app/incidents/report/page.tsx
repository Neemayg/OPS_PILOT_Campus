"use client"

import { useState } from "react"
import { useRouter } from "next/navigation"
import Link from "next/link"
import { ChevronRight, Mic, Camera, AlertTriangle, Loader2 } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Textarea } from "@/components/ui/textarea"
import { Input } from "@/components/ui/input"
import { IncidentApi, isApiError } from "@/domain/api/client"

export default function ReportIncidentPage() {
  const router = useRouter()

  const [description, setDescription] = useState("")
  const [reporter, setReporter] = useState("Aisha Khan")
  const [isSubmitting, setIsSubmitting] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    setIsSubmitting(true)
    setError(null)

    try {
      // POST to Rust backend — snake_case body
      const incident = await IncidentApi.create(description, reporter)
      // Navigate to understanding page for the new incident
      router.push(`/app/incidents/${incident.id}`)
    } catch (err) {
      if (isApiError(err)) {
        setError(
          err.status === 503
            ? "The backend is temporarily unavailable. Please try again."
            : err.status === 422
              ? "Invalid input. Please check the incident description."
              : `Backend error (${err.status}): ${err.message}`
        )
      } else {
        setError("Could not reach the OpsPilot backend. Is it running on port 8000?")
      }
      setIsSubmitting(false)
    }
  }

  return (
    <div className="max-w-3xl mx-auto space-y-8">
      {/* Breadcrumb */}
      <nav className="flex items-center text-small text-content-secondary gap-2 mb-4">
        <Link href="/app/incidents" className="hover:text-content-primary transition-colors">Incidents</Link>
        <ChevronRight className="h-4 w-4" />
        <span className="text-content-primary font-medium">Report incident</span>
      </nav>

      {/* Header */}
      <div>
        <h1 className="text-h1 font-semibold text-content-primary">Report an incident</h1>
        <p className="text-body text-content-secondary mt-1">
          Turn a frontline signal into a verified operational record.
        </p>
      </div>

      {/* Error Banner */}
      {error && (
        <div className="flex items-start gap-3 p-4 rounded-lg border border-red-200 bg-red-50">
          <AlertTriangle className="h-5 w-5 text-red-500 shrink-0 mt-0.5" />
          <div>
            <p className="text-small font-medium text-red-800">Submission failed</p>
            <p className="text-small text-red-600 mt-1">{error}</p>
          </div>
        </div>
      )}

      {/* Main Form */}
      <form onSubmit={handleSubmit}>
        <Card className="border-border shadow-sm p-6 space-y-8">

          <div className="space-y-4">
            <div>
              <h2 className="text-h3 font-semibold">Describe the issue...</h2>
              <p className="text-small text-content-secondary">
                Share what happened and where. Gemini will extract the structured signal.
              </p>
            </div>

            <div className="space-y-3">
              <Textarea
                placeholder="Describe the incident..."
                value={description}
                onChange={(e) => setDescription(e.target.value)}
                className="bg-surface border-border min-h-[140px] text-body"
                required
                disabled={isSubmitting}
              />

              <div className="flex gap-2">
                <Button type="button" variant="outline" size="sm" className="bg-canvas border-border text-content-primary shadow-sm h-8" disabled>
                  <Mic className="h-4 w-4 mr-2 text-content-secondary" />
                  Use Voice
                </Button>
                <Button type="button" variant="outline" size="sm" className="bg-canvas border-border text-content-primary shadow-sm h-8" disabled>
                  <Camera className="h-4 w-4 mr-2 text-content-secondary" />
                  Add Photo
                </Button>
              </div>
            </div>

            <div className="bg-canvas border border-border rounded-control p-4 text-small text-content-secondary">
              No attachments added.
            </div>
          </div>

          <div className="space-y-2">
            <label htmlFor="reporter" className="text-small font-medium text-content-primary block">
              Reporter
            </label>
            <Input
              id="reporter"
              value={reporter}
              onChange={(e) => setReporter(e.target.value)}
              className="max-w-md"
              disabled={isSubmitting}
              required
            />
          </div>

          <div className="pt-4 border-t border-border flex items-center justify-between">
            <Button type="button" variant="ghost" onClick={() => router.back()} disabled={isSubmitting}>
              Cancel
            </Button>
            <Button type="submit" disabled={isSubmitting || !description.trim()}>
              {isSubmitting ? (
                <>
                  <Loader2 className="h-4 w-4 mr-2 animate-spin" />
                  Reporting…
                </>
              ) : (
                "Report Incident"
              )}
            </Button>
          </div>
        </Card>
      </form>

      {/* What happens next */}
      <div className="pt-4">
        <h3 className="text-small font-semibold mb-6">What happens next</h3>
        <div className="flex flex-col md:flex-row gap-6 md:gap-4 md:items-start text-small text-content-secondary">
          <div className="flex-1 flex gap-3">
            <div className="w-6 h-6 rounded-full bg-brand-green-soft text-brand-green-dark flex items-center justify-center font-medium text-caption shrink-0">1</div>
            <div>Gemini understands your signal</div>
          </div>
          <div className="flex-1 flex gap-3">
            <div className="w-6 h-6 rounded-full bg-brand-green-soft text-brand-green-dark flex items-center justify-center font-medium text-caption shrink-0">2</div>
            <div>OpsPilot assembles operational context</div>
          </div>
          <div className="flex-1 flex gap-3">
            <div className="w-6 h-6 rounded-full bg-brand-green-soft text-brand-green-dark flex items-center justify-center font-medium text-caption shrink-0">3</div>
            <div>Laya generates a decision, policy gates it</div>
          </div>
          <div className="flex-1 flex gap-3">
            <div className="w-6 h-6 rounded-full bg-brand-green-soft text-brand-green-dark flex items-center justify-center font-medium text-caption shrink-0">4</div>
            <div>A supervisor reviews and assigns</div>
          </div>
        </div>
        <p className="text-small text-content-secondary mt-8 pt-4">
          You can review extracted details before anything is assigned.
        </p>
      </div>
    </div>
  )
}
