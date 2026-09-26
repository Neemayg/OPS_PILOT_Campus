"use client"

import { useEffect } from "react"
import { useParams, useRouter } from "next/navigation"
import Link from "next/link"
import { ChevronRight, Check, MapPin, Settings2, User, History, FileText, Users, AlertCircle } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent } from "@/components/ui/card"
import { useOpsStore } from "@/domain/store"
import { IncidentStatus } from "@/domain/models"

const stepMap: { id: number, name: string, statusKey: IncidentStatus[] }[] = [
  { id: 1, name: "Signal", statusKey: ["NEW", "UNDERSTANDING"] },
  { id: 2, name: "Understanding", statusKey: ["CONTEXTUALIZED"] },
  { id: 3, name: "Context", statusKey: ["DECISION_PENDING", "AWAITING_APPROVAL"] },
  { id: 4, name: "Decision", statusKey: ["ASSIGNED"] },
  { id: 5, name: "Govern", statusKey: ["IN_PROGRESS", "REWORK_REQUIRED"] },
  { id: 6, name: "Action", statusKey: ["AWAITING_VERIFICATION"] },
  { id: 7, name: "Evidence", statusKey: ["AWAITING_VERIFICATION"] },
  { id: 8, name: "Verification", statusKey: ["RESOLVED"] },
  { id: 9, name: "Outcome", statusKey: ["CLOSED"] },
]

export default function IncidentDetailPage() {
  const params = useParams()
  const router = useRouter()
  const id = params.id as string
  
  const incident = useOpsStore(state => state.incidents[id])
  const outcomes = useOpsStore(state => state.outcomes)
  
  // Find outcome for this incident if it exists
  const outcome = Object.values(outcomes).find(o => o.incidentId === id)

  // Redirect if not found
  useEffect(() => {
    if (!incident) {
      router.push("/app")
    }
  }, [incident, router])

  if (!incident) return null

  // Calculate current progress step
  const currentIndex = stepMap.findIndex(s => s.statusKey.includes(incident.status))
  const displaySteps = stepMap.map((step, idx) => ({
    ...step,
    status: idx < currentIndex ? 'complete' : idx === currentIndex ? 'current' : 'upcoming'
  }))
  
  // Hardcoded current status mappings
  if (incident.status === "ASSIGNED") displaySteps[4].status = "current";

  const signal = incident.extractedSignal
  const decision = incident.decision
  const ctx = incident.context

  return (
    <div className="max-w-7xl mx-auto space-y-8 pb-20">
      
      {/* Breadcrumb */}
      <nav className="flex items-center text-small text-content-secondary gap-2 mb-4">
        <Link href="/app/incidents" className="hover:text-content-primary transition-colors">Incidents</Link>
        <ChevronRight className="h-4 w-4" />
        <span className="text-content-primary font-medium">{id}</span>
      </nav>

      {/* Header */}
      <div className="flex flex-col md:flex-row md:justify-between md:items-start gap-4 pb-6 border-b border-border">
        <div>
          <div className="flex items-center gap-3 mb-1">
            <span className="font-mono text-small text-content-secondary">{id}</span>
            <Badge variant="secondary" className="bg-brand-green-soft text-brand-green-dark">{incident.status}</Badge>
            {incident.priority && (
              <Badge variant="destructive" className="bg-error-surface text-error border-error-surface">{incident.priority}</Badge>
            )}
          </div>
          <h1 className="text-h1 font-semibold text-content-primary">{signal?.issue || "Incident"} in {ctx?.location?.room || "Location"}</h1>
        </div>
        
        <div className="flex gap-2 items-center">
          {incident.status === "AWAITING_APPROVAL" && (
            <Button className="bg-brand-green hover:bg-brand-green-dark text-surface" asChild>
              <Link href={`/app/incidents/${id}/decision`}>
                <Check className="h-4 w-4 mr-2" />
                Review Decision
              </Link>
            </Button>
          )}
          {incident.status === "AWAITING_VERIFICATION" && (
            <Button className="bg-brand-green hover:bg-brand-green-dark text-surface" asChild>
              <Link href={`/app/incidents/${id}/verification`}>
                <Check className="h-4 w-4 mr-2" />
                Verify Resolution
              </Link>
            </Button>
          )}
          {incident.status === "RESOLVED" && (
            <Button className="bg-brand-green hover:bg-brand-green-dark text-surface" onClick={() => useOpsStore.getState().closeIncident(id)}>
              Close Incident
            </Button>
          )}
          <Button variant="outline" className="bg-surface">More</Button>
        </div>
      </div>

      {/* Metadata Row */}
      <div className="grid grid-cols-2 md:grid-cols-6 gap-6 text-small pb-6 border-b border-border">
        <div>
          <div className="text-content-secondary mb-1">Location</div>
          <div className="font-medium text-content-primary">
            {ctx?.location ? `${ctx.location.organization} · ${ctx.location.building} · ${ctx.location.floor} · ${ctx.location.room}` : "-"}
          </div>
        </div>
        <div>
          <div className="text-content-secondary mb-1">Asset</div>
          <div className="font-medium text-content-primary">{ctx?.asset?.id || "-"}</div>
        </div>
        <div>
          <div className="text-content-secondary mb-1">SLA</div>
          <div className="font-medium text-brand-green-dark">Due in 42 min</div>
        </div>
        <div>
          <div className="text-content-secondary mb-1">Reporter</div>
          <div className="font-medium text-content-primary">Aisha Khan</div>
        </div>
        <div>
          <div className="text-content-secondary mb-1">Owner</div>
          <div className="font-medium text-content-primary">Priya Sharma</div>
        </div>
        <div>
          <div className="text-content-secondary mb-1">Created</div>
          <div className="font-medium text-content-primary">Today, {new Date(incident.createdAt).toLocaleTimeString([], {hour: '2-digit', minute:'2-digit'})}</div>
        </div>
      </div>

      {/* Progress Bar */}
      <div className="relative py-4">
        <div className="absolute top-1/2 left-0 right-0 h-0.5 bg-border -translate-y-1/2 z-0"></div>
        <div className="relative z-10 flex justify-between items-center text-small">
          {displaySteps.map((step) => (
            <div key={step.id} className="flex items-center gap-2 bg-canvas px-2">
              <div className={`w-5 h-5 rounded-full flex items-center justify-center text-caption font-medium border ${
                step.status === 'complete' ? 'bg-brand-green border-brand-green text-surface' :
                step.status === 'current' ? 'bg-canvas border-brand-green text-brand-green-dark border-2' :
                'bg-surface border-border text-content-muted'
              }`}>
                {step.status === 'complete' ? <Check className="h-3 w-3" /> : step.id}
              </div>
              <span className={`hidden md:block ${
                step.status === 'complete' ? 'text-brand-green-dark font-medium' :
                step.status === 'current' ? 'text-content-primary font-medium' :
                'text-content-muted'
              }`}>{step.name}</span>
            </div>
          ))}
        </div>
      </div>

      {/* Main Content Area */}
      <div className="grid md:grid-cols-[1fr_350px] gap-8 pt-4">
        
        {/* Left Column (Timeline) */}
        <div>
          <div className="flex justify-between items-center mb-6">
            <h2 className="text-h2 font-semibold">Operational timeline</h2>
            <span className="text-small text-content-secondary">{incident.events.length} events</span>
          </div>

          <div className="space-y-8 relative before:absolute before:inset-0 before:ml-2.5 before:-translate-x-px md:before:mx-auto md:before:translate-x-0 before:h-full before:w-0.5 before:bg-border">
            
            {incident.events.map((evt, idx) => (
              <div key={evt.id} className="relative flex items-start gap-6">
                <div className={`w-2.5 h-2.5 rounded-full ${idx === incident.events.length - 1 ? 'bg-surface border-2 border-brand-green' : 'bg-brand-green'} shrink-0 mt-2 z-10`}></div>
                <div className="flex-1">
                  <div className="flex justify-between items-start mb-1">
                    <div>
                      <h3 className="text-small font-semibold">
                        {evt.type === 'SIGNAL_RECEIVED' && 'Signal received'}
                        {evt.type === 'UNDERSTANDING_STARTED' && 'Gemini understood input'}
                        {evt.type === 'CONTEXT_ASSEMBLED' && 'Operational context assembled'}
                        {evt.type === 'DECISION_GENERATED' && 'OpsPilot recommended decision'}
                        {evt.type === 'POLICY_APPLIED' && 'Policy required approval'}
                        {evt.type === 'DECISION_APPROVED' && 'Decision approved and assigned'}
                        {evt.type === 'TASK_ACCEPTED' && 'Task accepted'}
                        {evt.type === 'WORK_STARTED' && 'Work started'}
                        {evt.type === 'TASK_BLOCKED' && 'Task blocked'}
                        {evt.type === 'WORK_RESUMED' && 'Work resumed'}
                        {evt.type === 'EVIDENCE_ADDED' && 'Evidence added'}
                        {evt.type === 'TASK_COMPLETED' && 'Task completed and awaiting verification'}
                        {evt.type === 'RESOLUTION_CONFIRMED' && 'Resolution confirmed'}
                        {evt.type === 'VERIFICATION_FAILED' && 'Verification failed'}
                        {evt.type === 'OUTCOME_RECORDED' && 'Outcome recorded'}
                        {evt.type === 'INCIDENT_CLOSED' && 'Incident closed'}
                      </h3>
                      <p className="text-caption text-content-secondary">{evt.actor.name} · {evt.actor.role}</p>
                    </div>
                    <span className="text-caption font-mono text-content-muted">{new Date(evt.timestamp).toLocaleTimeString([], {hour: '2-digit', minute:'2-digit'})}</span>
                  </div>
                  {evt.type === 'SIGNAL_RECEIVED' ? (
                     <div className="bg-brand-green-soft/30 p-3 rounded-card text-small border border-border mt-2">
                       "{evt.description}"
                     </div>
                  ) : (
                    <p className="text-small text-content-secondary mt-1">{evt.description}</p>
                  )}
                </div>
              </div>
            ))}

          </div>
        </div>

        {/* Right Column (Panels) */}
        <div className="space-y-6">
          
          {/* Decision pending panel */}
          {decision && (
            <div className="space-y-4">
              <div className="flex justify-between items-center">
                <h3 className="font-semibold text-content-primary">Decision pending</h3>
                <Badge variant="secondary" className="bg-brand-green-soft text-brand-green-dark">{decision.confidence}% confidence</Badge>
              </div>
              
              <Card className="shadow-none border-border">
                <CardContent className="p-0">
                  <ul className="divide-y divide-border text-small">
                    <li className="flex justify-between p-3 px-4">
                      <span className="text-content-secondary">Priority</span>
                      <span className="font-semibold">{decision.recommendedPriority}</span>
                    </li>
                    <li className="flex justify-between p-3 px-4">
                      <span className="text-content-secondary">Team</span>
                      <span className="font-medium">HVAC Maintenance</span>
                    </li>
                    <li className="flex justify-between p-3 px-4">
                      <span className="text-content-secondary">Technician</span>
                      <span className="font-medium">Ravi Kumar</span>
                    </li>
                    <li className="flex justify-between p-3 px-4">
                      <span className="text-content-secondary">Approval</span>
                      <span className="font-medium text-brand-green-dark">{decision.approvalRequired ? "Required" : "Auto"}</span>
                    </li>
                  </ul>
                  <div className="p-4 bg-canvas border-t border-border">
                    <h4 className="text-caption font-semibold tracking-wide uppercase text-content-secondary mb-1">Rationale</h4>
                    <p className="text-small text-content-secondary leading-relaxed mb-3">
                      {decision.rationale}
                    </p>
                    <div className="flex gap-4">
                      <Link href={`/app/incidents/${id}/decision`} className="text-small font-medium text-brand-green-dark hover:underline underline-offset-4">Why this decision?</Link>
                    </div>
                  </div>
                </CardContent>
              </Card>
            </div>
          )}

          {/* Context panel */}
          <div className="space-y-4">
            <h3 className="font-semibold text-content-primary">Context</h3>
            <Card className="shadow-none border-border">
              <CardContent className="p-0">
                <ul className="divide-y divide-border text-small">
                  <li className="flex gap-3 p-3 px-4 items-center">
                    <AlertCircle className="h-4 w-4 text-content-muted shrink-0" />
                    <span>Incident <span className="font-mono">{id}</span></span>
                  </li>
                  <li className="flex gap-3 p-3 px-4 items-center">
                    <MapPin className="h-4 w-4 text-content-muted shrink-0" />
                    <span>{ctx?.location?.room || "Room"}</span>
                  </li>
                  <li className="flex gap-3 p-3 px-4 items-center">
                    <Settings2 className="h-4 w-4 text-content-muted shrink-0" />
                    <span>{ctx?.asset?.id || "Asset"}</span>
                  </li>
                  <li className="flex gap-3 p-3 px-4 items-center">
                    <History className="h-4 w-4 text-content-muted shrink-0" />
                    <span>{ctx?.assetHistory?.length || 0} similar incidents</span>
                  </li>
                  <li className="flex gap-3 p-3 px-4 items-center">
                    <User className="h-4 w-4 text-content-muted shrink-0" />
                    <span>Ravi Kumar</span>
                  </li>
                  <li className="flex gap-3 p-3 px-4 items-center">
                    <Users className="h-4 w-4 text-content-muted shrink-0" />
                    <span>HVAC Maintenance</span>
                  </li>
                  <li className="flex gap-3 p-3 px-4 items-start">
                    <FileText className="h-4 w-4 text-content-muted shrink-0 mt-0.5" />
                    <span>Occupied-room water leakage policy</span>
                  </li>
                </ul>
                <div className="p-4 bg-canvas border-t border-border">
                  <Link href={`/app/incidents/${id}/context`} className="text-small font-medium text-brand-green-dark hover:underline underline-offset-4">View full context</Link>
                </div>
              </CardContent>
            </Card>
          </div>

          {/* Evidence panel */}
          <div className="space-y-4">
            <h3 className="font-semibold text-content-primary">Evidence</h3>
            <Card className="shadow-none border-border">
              <CardContent className="p-4 text-small text-content-secondary">
                <p className="font-medium text-content-primary mb-1">No evidence yet</p>
                <p>Evidence will appear after work begins.</p>
              </CardContent>
            </Card>
          </div>

          {/* Outcome panel */}
          {outcome && (
            <div className="space-y-4">
              <h3 className="font-semibold text-content-primary">Outcome</h3>
              <Card className="shadow-none border-border">
                <CardContent className="p-0 text-small">
                  <div className="p-4 px-6 border-b border-border">
                    <Badge variant={outcome.type === "RESOLVED" ? "secondary" : "destructive"} className={outcome.type === "RESOLVED" ? "bg-brand-green-soft text-brand-green-dark" : "bg-error-surface text-error border-error-surface"}>
                      {outcome.type.replace("_", " ")}
                    </Badge>
                  </div>
                  <ul className="divide-y divide-border">
                    <li className="flex justify-between p-3 px-4">
                      <span className="text-content-secondary">Summary</span>
                      <span className="font-medium text-right max-w-[200px]">{outcome.summary}</span>
                    </li>
                    <li className="flex justify-between p-3 px-4">
                      <span className="text-content-secondary">Verified By</span>
                      <span className="font-medium">{outcome.verifiedBy}</span>
                    </li>
                    <li className="flex justify-between p-3 px-4">
                      <span className="text-content-secondary">Time</span>
                      <span className="font-medium">{new Date(outcome.verifiedAt).toLocaleTimeString([], {hour: '2-digit', minute:'2-digit'})}</span>
                    </li>
                    <li className="flex justify-between p-3 px-4">
                      <span className="text-content-secondary">Memory Status</span>
                      <span className="font-medium text-brand-green-dark">Recorded to Asset</span>
                    </li>
                  </ul>
                </CardContent>
              </Card>
            </div>
          )}
          
        </div>
      </div>

      {/* Sticky Footer */}
      <div className="fixed bottom-0 right-0 left-0 md:left-64 bg-canvas/80 backdrop-blur-md border-t border-border p-4 sm:px-8 flex justify-between items-center z-40">
        <div className="flex gap-4">
          <Button variant="ghost" className="text-content-secondary hidden sm:inline-flex" asChild>
            <Link href={`/app/incidents/${id}/context`}>View Context</Link>
          </Button>
          <Button variant="ghost" className="text-content-secondary hidden sm:inline-flex">View Evidence</Button>
          <Button variant="ghost" className="text-content-secondary" asChild>
            <Link href={`/app/incidents/${id}/replay`}>Replay</Link>
          </Button>
        </div>
        <div>
          <Button variant="outline" className="bg-surface" asChild>
            <Link href="/app/graph">Open Graph</Link>
          </Button>
        </div>
      </div>

    </div>
  )
}
