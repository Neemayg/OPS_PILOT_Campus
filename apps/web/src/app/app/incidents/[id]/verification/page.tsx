"use client"

import { useEffect, useState } from "react"
import { useParams, useRouter } from "next/navigation"
import Link from "next/link"
import { ChevronRight, ShieldCheck, AlertCircle, FileText, Camera, Info, Loader2, Image as ImageIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent } from "@/components/ui/card"
import { useOpsStore } from "@/domain/store"

export default function VerificationPage() {
  const router = useRouter()
  const params = useParams()
  const id = params.id as string
  
  const incident = useOpsStore(state => state.incidents[id])
  const task = useOpsStore(state => incident?.taskId ? state.tasks[incident.taskId] : null)
  const verifyResolution = useOpsStore(state => state.verifyResolution)

  const [isVerifying, setIsVerifying] = useState(false)
  const [selectedOutcome, setSelectedOutcome] = useState<"RESOLVED" | "PARTIALLY_RESOLVED" | "NOT_RESOLVED" | null>(null)
  const [reason, setReason] = useState("")

  // Redirect if not found
  useEffect(() => {
    if (!incident) {
      router.push("/app")
    }
  }, [incident, router])

  if (!incident) return null

  const handleVerify = async () => {
    if (!selectedOutcome) return;
    if (selectedOutcome !== "RESOLVED" && !reason.trim()) return;

    setIsVerifying(true)
    setTimeout(() => {
      try {
        verifyResolution(id, selectedOutcome, reason)
        router.push(`/app/incidents/${id}`)
      } catch(err) {
        console.error(err)
        setIsVerifying(false)
      }
    }, 600)
  }

  const signal = incident.extractedSignal
  const ctx = incident.context

  return (
    <div className="max-w-7xl mx-auto space-y-8 pb-24">
      
      {/* Breadcrumb */}
      <nav className="flex items-center text-small text-content-secondary gap-2 mb-4">
        <Link href="/app/incidents" className="hover:text-content-primary transition-colors">Incidents</Link>
        <ChevronRight className="h-4 w-4" />
        <Link href={`/app/incidents/${id}`} className="hover:text-content-primary transition-colors">{id}</Link>
        <ChevronRight className="h-4 w-4" />
        <span className="text-content-primary font-medium">Verify Resolution</span>
      </nav>

      {/* Header */}
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
        <div>
          <div className="flex items-center gap-3 mb-1">
            <span className="font-mono text-small text-content-secondary">{id}</span>
            <Badge variant="secondary" className="bg-brand-green-soft text-brand-green-dark">Verification Required</Badge>
          </div>
          <h1 className="text-h1 font-semibold text-content-primary">Review completed work</h1>
        </div>
      </div>

      <div className="grid md:grid-cols-3 gap-8">
        
        {/* Left Column (Evidence and Details) */}
        <div className="md:col-span-2 space-y-6">
          <Card className="shadow-none border-border">
            <div className="p-6 pb-4 border-b border-border">
              <h2 className="text-h3 font-semibold flex items-center gap-2">
                <Camera className="h-5 w-5 text-brand-green" />
                Technician Evidence
              </h2>
            </div>
            <CardContent className="p-6">
              {task?.evidence?.length ? (
                <div className="grid sm:grid-cols-2 gap-4">
                  {task.evidence.map(ev => (
                    <div key={ev.id} className="space-y-2">
                      <div className="relative aspect-video bg-canvas rounded-card border border-border overflow-hidden">
                        <div className="absolute inset-0 bg-content-muted/10 flex items-center justify-center">
                           <ImageIcon className="h-12 w-12 text-content-muted opacity-30" />
                        </div>
                      </div>
                      <div className="flex justify-between items-center text-small">
                        <span className="font-medium">{ev.type}</span>
                        <span className="text-content-secondary">{new Date(ev.capturedAt).toLocaleTimeString([], {hour: '2-digit', minute:'2-digit'})}</span>
                      </div>
                    </div>
                  ))}
                </div>
              ) : (
                <div className="text-small text-content-secondary bg-surface p-4 border border-border rounded-control">
                  No evidence provided.
                </div>
              )}
            </CardContent>
          </Card>

          <Card className="shadow-none border-border">
            <div className="p-6 pb-4 border-b border-border">
              <h2 className="text-h3 font-semibold">Verification Result</h2>
              <p className="text-small text-content-secondary mt-1">Determine if the reported issue has been operationally resolved.</p>
            </div>
            <CardContent className="p-6 space-y-6">
              
              <div className="grid grid-cols-1 sm:grid-cols-3 gap-4">
                <button 
                  onClick={() => setSelectedOutcome("RESOLVED")}
                  className={`p-4 rounded-card border text-left flex flex-col gap-2 transition-all ${
                    selectedOutcome === "RESOLVED" 
                      ? "bg-brand-green-soft border-brand-green ring-1 ring-brand-green" 
                      : "bg-surface border-border hover:border-brand-green/40"
                  }`}
                >
                  <ShieldCheck className={`h-6 w-6 ${selectedOutcome === "RESOLVED" ? "text-brand-green-dark" : "text-content-muted"}`} />
                  <span className="font-semibold text-content-primary">Resolved</span>
                  <span className="text-caption text-content-secondary leading-tight">Work is complete and issue is fully resolved.</span>
                </button>
                
                <button 
                  onClick={() => setSelectedOutcome("PARTIALLY_RESOLVED")}
                  className={`p-4 rounded-card border text-left flex flex-col gap-2 transition-all ${
                    selectedOutcome === "PARTIALLY_RESOLVED" 
                      ? "bg-warning-surface/30 border-warning ring-1 ring-warning" 
                      : "bg-surface border-border hover:border-warning/40"
                  }`}
                >
                  <AlertCircle className={`h-6 w-6 ${selectedOutcome === "PARTIALLY_RESOLVED" ? "text-warning" : "text-content-muted"}`} />
                  <span className="font-semibold text-content-primary">Partially Resolved</span>
                  <span className="text-caption text-content-secondary leading-tight">Needs additional follow-up or secondary task.</span>
                </button>

                <button 
                  onClick={() => setSelectedOutcome("NOT_RESOLVED")}
                  className={`p-4 rounded-card border text-left flex flex-col gap-2 transition-all ${
                    selectedOutcome === "NOT_RESOLVED" 
                      ? "bg-error-surface/50 border-error ring-1 ring-error" 
                      : "bg-surface border-border hover:border-error/40"
                  }`}
                >
                  <AlertCircle className={`h-6 w-6 ${selectedOutcome === "NOT_RESOLVED" ? "text-error" : "text-content-muted"}`} />
                  <span className="font-semibold text-content-primary">Not Resolved</span>
                  <span className="text-caption text-content-secondary leading-tight">Return to technician for immediate rework.</span>
                </button>
              </div>

              {(selectedOutcome === "PARTIALLY_RESOLVED" || selectedOutcome === "NOT_RESOLVED") && (
                <div className="space-y-2 animate-in fade-in slide-in-from-top-2 duration-200">
                  <label className="text-small font-medium">Reason for Rework / Partial Resolution</label>
                  <textarea 
                    value={reason}
                    onChange={(e) => setReason(e.target.value)}
                    placeholder="Provide clear instructions on what remains to be fixed..."
                    className="w-full min-h-[100px] p-3 rounded-control border border-border bg-canvas text-small focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-brand-green"
                  />
                </div>
              )}

            </CardContent>
          </Card>
        </div>

        {/* Right side context */}
        <div>
          <Card className="shadow-none border-border sticky top-24">
            <div className="p-6 pb-4 border-b border-border">
              <h3 className="font-semibold text-content-primary">Operational Context</h3>
            </div>
            <CardContent className="p-0">
              <div className="divide-y divide-border">
                <div className="p-4 px-6">
                  <h4 className="text-caption font-semibold tracking-wide uppercase text-brand-green-dark mb-1">Reported Issue</h4>
                  <p className="text-small">{signal?.issue || "Issue"} in {ctx?.location?.room || "Location"}</p>
                </div>
                <div className="p-4 px-6">
                  <h4 className="text-caption font-semibold tracking-wide uppercase text-brand-green-dark mb-1">Asset</h4>
                  <p className="text-small">{ctx?.asset?.id || "Asset"}</p>
                </div>
                <div className="p-4 px-6">
                  <h4 className="text-caption font-semibold tracking-wide uppercase text-brand-green-dark mb-1">Task Performed</h4>
                  <p className="text-small">{task?.title || "Task"}</p>
                </div>
                <div className="p-4 px-6 flex justify-between">
                  <h4 className="text-caption font-semibold tracking-wide uppercase text-brand-green-dark">Technician</h4>
                  <span className="text-small font-medium">{task?.assigneeId === "TECH-1" ? "Ravi Kumar" : "Technician"}</span>
                </div>
                <div className="p-4 px-6 flex justify-between bg-warning-surface/30">
                  <h4 className="text-caption font-semibold tracking-wide uppercase text-warning-dark">Policy Note</h4>
                  <span className="text-small font-medium text-warning-dark text-right">Verification required by policy</span>
                </div>
              </div>
            </CardContent>
          </Card>
        </div>
      </div>

      {/* Sticky Footer */}
      <div className="fixed bottom-0 right-0 left-0 md:left-64 bg-canvas/80 backdrop-blur-md border-t border-border p-4 sm:px-8 flex justify-between items-center z-50">
        <div className="flex items-center gap-2 text-small text-content-secondary hidden sm:flex">
          <Info className="h-4 w-4" />
          {selectedOutcome === "RESOLVED" && "Incident will be marked resolved and outcome recorded."}
          {selectedOutcome === "NOT_RESOLVED" && "Task will be reopened for rework."}
          {selectedOutcome === "PARTIALLY_RESOLVED" && "Task reopened, partial outcome recorded."}
          {!selectedOutcome && "Select a verification result to proceed."}
        </div>
        <div className="flex items-center gap-3 w-full sm:w-auto justify-end">
          <Button variant="outline" className="bg-surface" onClick={() => router.back()}>Cancel</Button>
          <Button 
            onClick={handleVerify} 
            disabled={isVerifying || !selectedOutcome || (selectedOutcome !== "RESOLVED" && !reason.trim())}
          >
            {isVerifying && <Loader2 className="mr-2 h-4 w-4 animate-spin" />}
            Confirm Verification
          </Button>
        </div>
      </div>

    </div>
  )
}
