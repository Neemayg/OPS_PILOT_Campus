"use client"

import { useEffect, useState } from "react"
import { useParams, useRouter } from "next/navigation"
import Link from "next/link"
import { ChevronRight, Settings2, ShieldCheck, Camera, FileText, CheckCircle, Activity, MapPin, Database } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent } from "@/components/ui/card"
import { useOpsStore } from "@/domain/store"
import { Outcome } from "@/domain/models"

export default function AssetHistoryPage() {
  const router = useRouter()
  const params = useParams()
  const id = params.id as string
  
  // Attempt to find the asset from known incidents since we don't have a standalone Asset store
  const incidents = useOpsStore(state => state.incidents)
  const outcomesObj = useOpsStore(state => state.outcomes)
  const tasks = useOpsStore(state => state.tasks)
  
  const allIncidents = Object.values(incidents)
  const allOutcomes = Object.values(outcomesObj).filter(o => o.assetId === id || o.type) // Mock fallback for demo
  
  // Find any context that mentions this asset
  const matchingIncident = allIncidents.find(inc => inc.context?.asset?.id === id)
  const asset = matchingIncident?.context?.asset || { id, name: id, type: "Unknown", status: "Operational" }
  const location = matchingIncident?.context?.location

  const assetOutcomes = allOutcomes.filter(o => {
     // match if outcome explicitly has assetId, OR if outcome's incident has this asset
     if (o.assetId === id) return true;
     const inc = incidents[o.incidentId];
     if (inc && inc.context?.asset?.id === id) return true;
     return false;
  })

  // Sort chronologically (newest first)
  assetOutcomes.sort((a, b) => new Date(b.verifiedAt).getTime() - new Date(a.verifiedAt).getTime())

  // Mounted guard
  const [mounted, setMounted] = useState(false)
  useEffect(() => setMounted(true), [])
  if (!mounted) return null

  return (
    <div className="max-w-4xl mx-auto space-y-8 pb-24">
      
      {/* Breadcrumb */}
      <nav className="flex items-center text-small text-content-secondary gap-2 mb-4">
        <Link href="/app/graph" className="hover:text-content-primary transition-colors">Operational Graph</Link>
        <ChevronRight className="h-4 w-4" />
        <span className="text-content-primary font-medium">{id}</span>
      </nav>

      {/* Header */}
      <div className="flex flex-col md:flex-row md:items-start justify-between gap-4">
        <div className="flex items-start gap-4">
          <div className="p-4 bg-surface border border-border rounded-xl">
             <Settings2 className="h-8 w-8 text-brand-green-dark" />
          </div>
          <div>
            <h1 className="text-h1 font-semibold text-content-primary">{asset.id}</h1>
            <p className="text-body text-content-secondary mb-2">{asset.type} · {location?.room || "Unknown Location"}</p>
            <Badge variant="outline" className="bg-brand-green-soft text-brand-green-dark border-transparent">
              {asset.status}
            </Badge>
          </div>
        </div>
        <Button variant="outline" className="bg-surface">
          <Database className="mr-2 h-4 w-4" />
          Full Specification
        </Button>
      </div>

      {/* Operational Memory */}
      <div className="space-y-4">
        <div className="flex items-center justify-between border-b border-border pb-2">
           <h2 className="text-h3 font-semibold flex items-center gap-2">
             <Activity className="h-5 w-5 text-content-muted" />
             Operational Memory
           </h2>
           <span className="text-small text-content-secondary">{assetOutcomes.length} recorded outcome{assetOutcomes.length !== 1 && 's'}</span>
        </div>
        
        {assetOutcomes.length === 0 ? (
          <div className="text-small text-content-secondary py-12 text-center bg-canvas rounded-card border border-border border-dashed">
            No verified outcomes or incidents recorded in operational memory.
          </div>
        ) : (
          <div className="space-y-6">
            {assetOutcomes.map((outcome, idx) => {
              const inc = incidents[outcome.incidentId]
              const tsk = tasks[outcome.taskId || inc?.taskId || ""]
              
              return (
                <div key={outcome.id} className="relative pl-8">
                  {/* Timeline track */}
                  {idx !== assetOutcomes.length - 1 && (
                    <div className="absolute left-[11px] top-8 bottom-[-24px] w-[2px] bg-border" />
                  )}
                  {/* Timeline dot */}
                  <div className="absolute left-0 top-1 w-6 h-6 rounded-full bg-surface border-2 border-brand-green flex items-center justify-center">
                    <div className="w-2 h-2 rounded-full bg-brand-green-dark" />
                  </div>
                  
                  <Card className="shadow-sm border-border overflow-hidden hover:border-content-muted transition-colors">
                    <div className={`px-5 py-3 border-b flex justify-between items-center ${
                      outcome.type === "RESOLVED" ? "bg-brand-green-soft border-brand-green/20" : "bg-warning-surface border-warning/20"
                    }`}>
                      <div className="flex items-center gap-2">
                        {outcome.type === "RESOLVED" ? <ShieldCheck className="h-4 w-4 text-brand-green-dark" /> : <ShieldCheck className="h-4 w-4 text-warning-dark" />}
                        <span className={`font-semibold text-small ${outcome.type === "RESOLVED" ? "text-brand-green-dark" : "text-warning-dark"}`}>
                          {outcome.type.replace("_", " ")}
                        </span>
                      </div>
                      <span className="text-caption text-content-secondary">
                        {new Date(outcome.verifiedAt).toLocaleDateString()} at {new Date(outcome.verifiedAt).toLocaleTimeString([], {hour: '2-digit', minute:'2-digit'})}
                      </span>
                    </div>
                    
                    <CardContent className="p-0">
                      <div className="grid md:grid-cols-3 divide-y md:divide-y-0 md:divide-x divide-border text-small">
                         <div className="p-5 space-y-3 md:col-span-2">
                            <div>
                               <div className="text-caption font-semibold uppercase text-content-secondary mb-1">Issue</div>
                               <div className="font-medium">{inc?.extractedSignal?.issue || "Issue Reported"}</div>
                            </div>
                            <div>
                               <div className="text-caption font-semibold uppercase text-content-secondary mb-1">Outcome Summary</div>
                               <div className="text-content-secondary leading-relaxed">{outcome.summary}</div>
                            </div>
                            {tsk && (
                               <div>
                                  <div className="text-caption font-semibold uppercase text-content-secondary mb-1">Action Performed</div>
                                  <div className="flex items-center gap-2">
                                     <CheckCircle className="h-4 w-4 text-content-muted" />
                                     <span>{tsk.title} (by {tsk.assigneeId === "TECH-1" ? "Ravi Kumar" : "Technician"})</span>
                                  </div>
                               </div>
                            )}
                         </div>
                         
                         <div className="p-5 bg-canvas/50 flex flex-col justify-between">
                            <div className="space-y-4">
                               <div>
                                  <div className="text-caption font-semibold uppercase text-content-secondary mb-1">Traceability</div>
                                  <Link href={`/app/incidents/${outcome.incidentId}`} className="text-brand-green hover:underline font-medium flex items-center gap-1">
                                    <FileText className="h-3 w-3" /> {outcome.incidentId}
                                  </Link>
                               </div>
                               <div>
                                  <div className="text-caption font-semibold uppercase text-content-secondary mb-1">Verified By</div>
                                  <div className="font-medium">{outcome.verifiedBy}</div>
                               </div>
                               {tsk?.evidence && tsk.evidence.length > 0 && (
                                 <div>
                                    <div className="text-caption font-semibold uppercase text-content-secondary mb-1">Evidence</div>
                                    <div className="flex items-center gap-1">
                                       <Camera className="h-3 w-3 text-content-muted" />
                                       <span>{tsk.evidence.length} file{tsk.evidence.length > 1 ? 's' : ''}</span>
                                    </div>
                                 </div>
                               )}
                            </div>
                            <Button variant="outline" size="sm" className="mt-4 w-full bg-surface" asChild>
                               <Link href={`/app/incidents/${outcome.incidentId}`}>View Record</Link>
                            </Button>
                         </div>
                      </div>
                    </CardContent>
                  </Card>
                </div>
              )
            })}
          </div>
        )}
      </div>

    </div>
  )
}
