"use client"

import { useEffect, useState } from "react"
import { useParams, useRouter } from "next/navigation"
import Link from "next/link"
import { ChevronRight, MapPin, Clock, Camera, Check, ShieldAlert, FileText, Image as ImageIcon, Loader2 } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent } from "@/components/ui/card"
import { useOpsStore } from "@/domain/store"

export default function TaskDetailPage() {
  const params = useParams()
  const router = useRouter()
  const id = params.id as string
  
  const task = useOpsStore(state => state.tasks[id])
  const incident = useOpsStore(state => task ? state.incidents[task.incidentId] : null)
  
  const acceptTask = useOpsStore(state => state.acceptTask)
  const startTask = useOpsStore(state => state.startTask)
  const addEvidence = useOpsStore(state => state.addEvidence)
  const completeTask = useOpsStore(state => state.completeTask)

  const [isProcessing, setIsProcessing] = useState(false)

  // Demo state for evidence flow
  const [showEvidenceCapture, setShowEvidenceCapture] = useState(false)
  const [isUploading, setIsUploading] = useState(false)

  useEffect(() => {
    if (!task && typeof window !== 'undefined') {
      router.push("/app/technician")
    }
  }, [task, router])

  if (!task || !incident) return null

  const handleAction = async (action: string) => {
    setIsProcessing(true)
    try {
      // Small simulated delay for feedback
      await new Promise(res => setTimeout(res, 500))
      
      switch(action) {
        case "ACCEPT":
          acceptTask(id)
          break;
        case "START":
          startTask(id)
          break;
        case "COMPLETE":
          completeTask(id)
          break;
      }
    } finally {
      setIsProcessing(false)
    }
  }

  const handleEvidenceSubmit = async () => {
    setIsUploading(true)
    setTimeout(() => {
      addEvidence(id, {
        id: `EV-${Date.now()}`,
        type: "Photo",
        url: "https://images.unsplash.com/photo-1591115765373-5207764f72e7?ixlib=rb-4.0.3&auto=format&fit=crop&w=800&q=80",
        capturedAt: new Date().toISOString(),
        capturedBy: "Ravi Kumar"
      })
      setIsUploading(false)
      setShowEvidenceCapture(false)
    }, 1200)
  }

  const ctx = incident.context
  const priority = incident.priority || "P1"

  return (
    <div className="max-w-3xl mx-auto space-y-6 pb-32 p-4 sm:p-0">
      
      {/* Breadcrumb */}
      <nav className="flex items-center text-small text-content-secondary gap-2 mb-2">
        <Link href="/app/technician" className="hover:text-content-primary transition-colors">My Work</Link>
        <ChevronRight className="h-4 w-4" />
        <span className="text-content-primary font-medium">{id}</span>
      </nav>

      {/* Header */}
      <div>
        <div className="flex flex-wrap items-center gap-2 mb-2">
          <Badge variant={priority === "P1" || priority === "P2" ? "destructive" : "secondary"} 
                 className={priority === "P1" ? "bg-error-surface text-error border-error-surface" : ""}>
            {priority}
          </Badge>
          <Badge variant="outline" className="bg-canvas border-border text-content-primary">
            {task.status}
          </Badge>
        </div>
        <h1 className="text-h2 font-semibold text-content-primary">{task.title}</h1>
        <p className="text-small text-content-secondary mt-1">Incident: <Link href={`/app/incidents/${incident.id}`} className="underline underline-offset-2">{incident.id}</Link></p>
      </div>

      <div className="grid grid-cols-2 gap-4 text-small">
        <div className="bg-canvas p-3 rounded-card border border-border">
          <div className="text-content-secondary mb-1">Location</div>
          <div className="font-medium text-content-primary">{ctx?.location?.room || "-"}</div>
        </div>
        <div className="bg-canvas p-3 rounded-card border border-border">
          <div className="text-content-secondary mb-1">Asset</div>
          <div className="font-medium text-content-primary">{ctx?.asset?.id || "-"}</div>
        </div>
        <div className="bg-canvas p-3 rounded-card border border-border">
          <div className="text-content-secondary mb-1">SLA</div>
          <div className="font-medium text-error">Due in 42 min</div>
        </div>
        <div className="bg-canvas p-3 rounded-card border border-border">
          <div className="text-content-secondary mb-1">Team</div>
          <div className="font-medium text-content-primary">HVAC Maintenance</div>
        </div>
      </div>

      {/* Relevant SOPs */}
      <Card className="shadow-none border-border">
        <div className="p-4 border-b border-border">
          <h3 className="font-semibold flex items-center gap-2">
            <FileText className="h-4 w-4 text-content-muted" /> Relevant SOP
          </h3>
        </div>
        <CardContent className="p-4 space-y-2 text-small">
          {ctx?.relevantProcedures?.map((step, idx) => (
             <div key={idx} className="flex gap-2 text-content-secondary">
               <span className="text-content-muted">{idx + 1}.</span>
               <span>{step}</span>
             </div>
          ))}
        </CardContent>
      </Card>

      {/* Evidence */}
      {(task.evidence.length > 0 || task.status === "In Progress") && (
        <Card className="shadow-none border-border">
          <div className="p-4 border-b border-border flex justify-between items-center">
            <h3 className="font-semibold flex items-center gap-2">
              <Camera className="h-4 w-4 text-content-muted" /> Evidence
            </h3>
            {task.status === "In Progress" && (
              <Button variant="ghost" size="sm" onClick={() => setShowEvidenceCapture(true)}>Add Photo</Button>
            )}
          </div>
          <CardContent className="p-4">
            {task.evidence.length === 0 ? (
              <div className="text-small text-content-secondary text-center py-4 bg-canvas rounded-control border border-border border-dashed">
                No evidence captured yet.
              </div>
            ) : (
              <div className="grid grid-cols-2 gap-3">
                {task.evidence.map(ev => (
                  <div key={ev.id} className="relative aspect-video bg-canvas rounded-control border border-border overflow-hidden group">
                    {/* Placeholder image representation for mock */}
                    <div className="absolute inset-0 bg-content-muted/20 flex items-center justify-center">
                      <ImageIcon className="h-8 w-8 text-content-muted opacity-50" />
                    </div>
                    <div className="absolute bottom-0 left-0 right-0 bg-surface/80 backdrop-blur text-caption px-2 py-1 flex justify-between">
                      <span>{ev.type}</span>
                      <span>{new Date(ev.capturedAt).toLocaleTimeString([], {hour: '2-digit', minute:'2-digit'})}</span>
                    </div>
                  </div>
                ))}
              </div>
            )}
          </CardContent>
        </Card>
      )}

      {/* Timeline/Activity */}
      <div className="pt-4">
        <h3 className="font-semibold mb-4">Activity</h3>
        <div className="space-y-4 relative before:absolute before:inset-0 before:ml-[11px] before:-translate-x-px before:h-full before:w-0.5 before:bg-border">
          {incident.events.map((evt, idx) => {
            // Filter events relevant to this task for the mobile view
            if (!evt.type.startsWith("TASK_") && !evt.type.startsWith("WORK_") && evt.type !== "EVIDENCE_ADDED" && evt.type !== "DECISION_APPROVED") return null;
            
            return (
              <div key={evt.id} className="relative flex items-start gap-4 text-small">
                <div className="w-2.5 h-2.5 rounded-full bg-brand-green shrink-0 mt-[5px] z-10 mx-[7px]"></div>
                <div>
                  <div className="flex gap-2 items-center">
                    <span className="font-medium text-content-primary">{evt.actor.name}</span>
                    <span className="text-content-muted text-caption">{new Date(evt.timestamp).toLocaleTimeString([], {hour: '2-digit', minute:'2-digit'})}</span>
                  </div>
                  <p className="text-content-secondary">{evt.description}</p>
                </div>
              </div>
            )
          })}
        </div>
      </div>

      {/* Sticky Bottom Bar for Actions */}
      <div className="fixed bottom-0 right-0 left-0 bg-surface border-t border-border p-4 flex flex-col sm:flex-row justify-center sm:justify-end gap-3 z-50">
        
        {task.status === "Assigned" && (
          <Button className="w-full sm:w-auto" size="lg" onClick={() => handleAction("ACCEPT")} disabled={isProcessing}>
            {isProcessing && <Loader2 className="mr-2 h-4 w-4 animate-spin" />}
            Accept Task
          </Button>
        )}
        
        {task.status === "Accepted" && (
          <Button className="w-full sm:w-auto bg-brand-green hover:bg-brand-green-dark text-surface" size="lg" onClick={() => handleAction("START")} disabled={isProcessing}>
            {isProcessing && <Loader2 className="mr-2 h-4 w-4 animate-spin" />}
            Start Work
          </Button>
        )}

        {task.status === "In Progress" && (
          <>
            <Button variant="outline" className="w-full sm:w-auto bg-canvas" size="lg">Mark Blocked</Button>
            <Button className="w-full sm:w-auto" size="lg" onClick={() => handleAction("COMPLETE")} disabled={isProcessing || task.evidence.length === 0}>
              {isProcessing && <Loader2 className="mr-2 h-4 w-4 animate-spin" />}
              Complete Task
            </Button>
          </>
        )}

        {task.status === "Completed" && (
          <div className="flex items-center justify-center w-full sm:w-auto px-4 py-2 text-brand-green-dark font-medium bg-brand-green-soft rounded-control">
            <Check className="mr-2 h-4 w-4" /> Task Completed
          </div>
        )}

      </div>

      {/* Evidence Capture Modal Mock */}
      {showEvidenceCapture && (
        <div className="fixed inset-0 z-50 bg-content-primary/90 flex flex-col">
          <div className="p-4 flex justify-between items-center text-surface bg-content-primary">
            <span>Add Photo</span>
            <Button variant="ghost" className="text-surface" onClick={() => setShowEvidenceCapture(false)}>Cancel</Button>
          </div>
          <div className="flex-1 flex items-center justify-center p-4">
            <div className="aspect-[3/4] w-full max-w-sm bg-surface rounded-card flex flex-col items-center justify-center text-content-muted">
              <Camera className="h-12 w-12 mb-2" />
              <p>Camera Viewfinder</p>
            </div>
          </div>
          <div className="p-6 bg-content-primary flex justify-center">
            <Button size="lg" className="w-full max-w-sm" onClick={handleEvidenceSubmit} disabled={isUploading}>
              {isUploading ? <Loader2 className="mr-2 h-4 w-4 animate-spin" /> : <Camera className="mr-2 h-4 w-4" />}
              Capture & Use
            </Button>
          </div>
        </div>
      )}

    </div>
  )
}
