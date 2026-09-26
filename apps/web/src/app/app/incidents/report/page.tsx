"use client"

import { useState } from "react"
import { useRouter } from "next/navigation"
import Link from "next/link"
import { ChevronRight, Mic, Camera } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Textarea } from "@/components/ui/textarea"
import { Input } from "@/components/ui/input"
import { useOpsStore } from "@/domain/store"

export default function ReportIncidentPage() {
  const router = useRouter()
  const reportIncident = useOpsStore(state => state.reportIncident)
  
  const [description, setDescription] = useState("")
  const [reporter, setReporter] = useState("Aisha Khan")
  const [isSubmitting, setIsSubmitting] = useState(false)

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    setIsSubmitting(true)
    
    // Simulate network delay
    setTimeout(() => {
      try {
        const newId = reportIncident(description, reporter)
        router.push(`/app/incidents/${newId}/understanding`)
      } catch (err) {
        console.error(err)
        setIsSubmitting(false)
      }
    }, 800)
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
        <p className="text-body text-content-secondary mt-1">Turn a frontline signal into a verified operational record.</p>
      </div>

      {/* Main Form */}
      <form onSubmit={handleSubmit}>
        <Card className="border-border shadow-sm p-6 space-y-8">
          
          <div className="space-y-4">
            <div>
              <h2 className="text-h3 font-semibold">Describe the issue...</h2>
              <p className="text-small text-content-secondary">Share what happened and where. You can add supporting evidence before reporting.</p>
            </div>
            
            <div className="space-y-3">
              <Textarea
                placeholder="Describe the incident..."
                value={description}
                onChange={(e) => setDescription(e.target.value)}
                className="bg-surface border-border min-h-[140px] text-body"
                required
              />
              
              <div className="flex gap-2">
                <Button type="button" variant="outline" size="sm" className="bg-canvas border-border text-content-primary shadow-sm h-8">
                  <Mic className="h-4 w-4 mr-2 text-content-secondary" />
                  Use Voice
                </Button>
                <Button type="button" variant="outline" size="sm" className="bg-canvas border-border text-content-primary shadow-sm h-8">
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
            />
          </div>

          <div className="pt-4 border-t border-border flex items-center justify-between">
            <Button type="button" variant="ghost" onClick={() => router.back()}>Cancel</Button>
            <Button type="submit" disabled={isSubmitting || !description}>
              {isSubmitting ? "Reporting..." : "Report Incident"}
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
            <div>Gemini understands</div>
          </div>
          
          <div className="flex-1 flex gap-3">
            <div className="w-6 h-6 rounded-full bg-brand-green-soft text-brand-green-dark flex items-center justify-center font-medium text-caption shrink-0">2</div>
            <div>OpsPilot assembles context</div>
          </div>
          
          <div className="flex-1 flex gap-3">
            <div className="w-6 h-6 rounded-full bg-brand-green-soft text-brand-green-dark flex items-center justify-center font-medium text-caption shrink-0">3</div>
            <div>A supervisor reviews the decision</div>
          </div>

        </div>
        <p className="text-small text-content-secondary mt-8 pt-4">You can review extracted details before anything is assigned.</p>
      </div>
    </div>
  )
}
