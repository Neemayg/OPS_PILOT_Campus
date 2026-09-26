"use client"

import { useEffect, useState } from "react"
import { useParams, useRouter } from "next/navigation"
import Link from "next/link"
import { ChevronRight, ChevronDown, Loader2 } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent } from "@/components/ui/card"
import { useOpsStore } from "@/domain/store"

export default function UnderstandingIncidentPage() {
  const router = useRouter()
  const params = useParams()
  const id = params.id as string
  
  const incident = useOpsStore(state => state.incidents[id])
  const confirmUnderstanding = useOpsStore(state => state.confirmUnderstanding)
  const assembleContext = useOpsStore(state => state.assembleContext)
  
  const [isConfirming, setIsConfirming] = useState(false)

  // Redirect if not found
  useEffect(() => {
    if (!incident) {
      router.push("/app")
    }
  }, [incident, router])

  if (!incident) return null

  const handleConfirm = () => {
    setIsConfirming(true)
    setTimeout(() => {
      try {
        confirmUnderstanding(id)
        assembleContext(id) // Generate context in background right after confirm
        router.push(`/app/incidents/${id}/context`)
      } catch (err) {
        console.error(err)
        setIsConfirming(false)
      }
    }, 600)
  }

  // Use either stored extracted signals or mock
  const signalDetails = incident.extractedSignal || {
    location: "Block B · Floor 2 · Room 204",
    asset: "AC-204",
    issue: "Water leakage",
    category: "HVAC",
    language: "Hindi / Hinglish",
    confidence: "High",
  }

  return (
    <div className="max-w-5xl mx-auto space-y-8 pb-20">
      {/* Breadcrumb */}
      <nav className="flex items-center text-small text-content-secondary gap-2 mb-4">
        <Link href="/app/incidents" className="hover:text-content-primary transition-colors">Incidents</Link>
        <ChevronRight className="h-4 w-4" />
        <Link href={`/app/incidents/${id}`} className="hover:text-content-primary transition-colors">{id}</Link>
        <ChevronRight className="h-4 w-4" />
        <span className="text-content-primary font-medium">Understanding</span>
      </nav>

      {/* Header */}
      <div>
        <div className="flex items-center gap-3 mb-1">
          <span className="font-mono text-small text-content-secondary">{id}</span>
          <Badge variant="secondary" className="bg-brand-green-soft text-brand-green-dark">Processing complete</Badge>
        </div>
        <h1 className="text-h1 font-semibold text-content-primary">Understanding incident</h1>
        <p className="text-small text-content-secondary font-mono mt-1">Gemini · Today, {new Date(incident.createdAt).toLocaleTimeString([], {hour: '2-digit', minute:'2-digit'})}</p>
      </div>

      <div className="grid md:grid-cols-3 gap-8">
        <div className="md:col-span-2 space-y-8">
          
          {/* Original Signal */}
          <section>
            <h2 className="text-h3 font-semibold mb-3">Original signal</h2>
            <Card className="shadow-none border-border">
              <CardContent className="p-6 text-body">
                "{incident.originalSignal || "Block B Room 204 AC se paani leak ho raha hai."}"
              </CardContent>
            </Card>
          </section>

          {/* Extracted Details */}
          <section>
            <div className="flex items-end justify-between mb-3">
              <h2 className="text-h3 font-semibold">Extracted details</h2>
              <span className="text-small text-content-secondary">Review and edit as needed</span>
            </div>
            
            <div className="space-y-2 mb-4">
              {[
                { label: "Location", value: signalDetails.location },
                { label: "Asset", value: signalDetails.asset },
                { label: "Issue", value: signalDetails.issue },
                { label: "Category", value: signalDetails.category },
                { label: "Language", value: signalDetails.language },
                { label: "Confidence", value: signalDetails.confidence },
              ].map((field) => (
                <div key={field.label} className="flex items-center">
                  <div className="w-32 text-small text-content-secondary shrink-0">{field.label}</div>
                  <div className="flex-1 bg-surface border border-border rounded-control px-3 py-2 text-small flex justify-between items-center">
                    <span>{field.value}</span>
                    <button className="text-content-secondary hover:text-content-primary text-small">Edit</button>
                  </div>
                </div>
              ))}
            </div>

            <div className="flex items-center gap-4">
              <Button variant="outline" size="sm" className="bg-canvas shadow-sm h-8">Add Photo</Button>
              <span className="text-small text-content-secondary">Review the extracted details before continuing.</span>
            </div>
          </section>

          {/* Clarification */}
          <section className="pt-4 border-t border-border">
            <button className="flex items-center justify-between w-full text-small font-medium text-content-primary py-2 hover:text-brand-green-dark transition-colors">
              Need clarification?
              <ChevronDown className="h-4 w-4" />
            </button>
          </section>
        </div>

        {/* Right Panel */}
        <div>
          <Card className="shadow-none border-border">
            <CardContent className="p-6 space-y-3">
              <h3 className="font-semibold text-content-primary">Understanding summary</h3>
              <p className="text-small text-content-secondary leading-relaxed">
                Gemini identified a likely HVAC water-leak incident in an occupied room.
              </p>
            </CardContent>
          </Card>
        </div>
      </div>

      {/* Sticky Footer */}
      <div className="fixed bottom-0 right-0 left-0 md:left-64 bg-canvas/80 backdrop-blur-md border-t border-border p-4 sm:px-8 flex justify-end items-center gap-3">
        <Button variant="outline" className="bg-surface">Edit Details</Button>
        <Button onClick={handleConfirm} disabled={isConfirming}>
          {isConfirming && <Loader2 className="mr-2 h-4 w-4 animate-spin" />}
          Confirm & Continue
        </Button>
      </div>
    </div>
  )
}
