"use client"

import { useEffect, useState } from "react"
import { useParams, useRouter } from "next/navigation"
import Link from "next/link"
import { ArrowRight, CheckCircle2, AlertCircle, Info, ChevronRight, Settings2, History, Users, User, FileText, ShieldAlert, Loader2 } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent } from "@/components/ui/card"
import { useOpsStore } from "@/domain/store"

export default function ContextPage() {
  const router = useRouter()
  const params = useParams()
  const id = params.id as string
  
  const incident = useOpsStore(state => state.incidents[id])
  const generateDecision = useOpsStore(state => state.generateDecision)

  const [isContinuing, setIsContinuing] = useState(false)

  // Redirect if not found
  useEffect(() => {
    if (!incident) {
      router.push("/app")
    }
  }, [incident, router])

  if (!incident) return null
  
  const ctx = incident.context

  const handleContinue = () => {
    setIsContinuing(true)
    setTimeout(() => {
      try {
        generateDecision(id) // generate decision in background
        router.push(`/app/incidents/${id}/decision`)
      } catch (err) {
        console.error(err)
        setIsContinuing(false)
      }
    }, 600)
  }

  return (
    <div className="max-w-7xl mx-auto space-y-8 pb-20">
      
      {/* Header */}
      <div className="flex flex-col md:flex-row md:justify-between md:items-start gap-4">
        <div>
          <div className="flex items-center gap-3 mb-1">
            <span className="font-mono text-small text-content-secondary">{id}</span>
            <Badge variant="secondary" className="bg-brand-green-soft text-brand-green-dark">Contextualized</Badge>
          </div>
          <h1 className="text-h1 font-semibold text-content-primary">Operational context</h1>
          <p className="text-small text-content-secondary mt-1">The recommendation is informed by the surrounding operation.</p>
        </div>
        <div className="text-small text-content-secondary flex items-center gap-2 bg-surface px-3 py-1.5 rounded-control border border-border">
          <FileText className="h-4 w-4" />
          Context assembled from operational records and OKF relationships.
        </div>
      </div>

      {/* OKF Chain */}
      <Card className="shadow-none border-border overflow-x-auto">
        <CardContent className="p-4 flex flex-nowrap items-center gap-2 text-small whitespace-nowrap min-w-max">
          <div className="flex items-center gap-1.5 font-medium text-brand-green-dark"><AlertCircle className="h-4 w-4" /> Incident {id}</div>
          <ChevronRight className="h-4 w-4 text-content-muted" />
          <div className="flex items-center gap-1.5"><Info className="h-4 w-4 text-content-muted" /> {ctx?.location?.room || "Room"}</div>
          <ChevronRight className="h-4 w-4 text-content-muted" />
          <div className="flex items-center gap-1.5"><Settings2 className="h-4 w-4 text-content-muted" /> {ctx?.asset?.id || "Asset"}</div>
          <ChevronRight className="h-4 w-4 text-content-muted" />
          <div className="flex items-center gap-1.5"><History className="h-4 w-4 text-content-muted" /> Asset history</div>
          <ChevronRight className="h-4 w-4 text-content-muted" />
          <div className="flex items-center gap-1.5"><Users className="h-4 w-4 text-content-muted" /> HVAC Maintenance</div>
          <ChevronRight className="h-4 w-4 text-content-muted" />
          <div className="flex items-center gap-1.5"><User className="h-4 w-4 text-content-muted" /> Ravi Kumar</div>
          <ChevronRight className="h-4 w-4 text-content-muted" />
          <div className="flex items-center gap-1.5"><FileText className="h-4 w-4 text-content-muted" /> SOP</div>
          <ChevronRight className="h-4 w-4 text-content-muted" />
          <div className="flex items-center gap-1.5"><ShieldAlert className="h-4 w-4 text-content-muted" /> Policy</div>
        </CardContent>
      </Card>

      <div className="grid md:grid-cols-2 lg:grid-cols-3 gap-6">
        
        {/* Left Column (Location & Asset) */}
        <div className="space-y-6">
          <Card className="shadow-none border-border">
            <div className="p-6 pb-4 border-b border-border">
              <h3 className="font-semibold text-content-primary">Location</h3>
            </div>
            <CardContent className="p-0">
              <ul className="divide-y divide-border text-small">
                <li className="flex justify-between p-4 px-6">
                  <span className="text-content-secondary">Organization</span>
                  <span className="font-medium">{ctx?.location?.organization || "-"}</span>
                </li>
                <li className="flex justify-between p-4 px-6">
                  <span className="text-content-secondary">Building</span>
                  <span className="font-medium">{ctx?.location?.building || "-"}</span>
                </li>
                <li className="flex justify-between p-4 px-6">
                  <span className="text-content-secondary">Floor</span>
                  <span className="font-medium">{ctx?.location?.floor || "-"}</span>
                </li>
                <li className="flex justify-between p-4 px-6">
                  <span className="text-content-secondary">Room</span>
                  <span className="font-medium">{ctx?.location?.room || "-"}</span>
                </li>
              </ul>
            </CardContent>
          </Card>

          <Card className="shadow-none border-border">
            <div className="p-6 pb-4 border-b border-border">
              <h3 className="font-semibold text-content-primary">Asset</h3>
            </div>
            <CardContent className="p-0">
              <ul className="divide-y divide-border text-small">
                <li className="flex justify-between p-4 px-6">
                  <span className="text-content-secondary">Asset</span>
                  <span className="font-medium">{ctx?.asset?.id || "-"}</span>
                </li>
                <li className="flex justify-between p-4 px-6">
                  <span className="text-content-secondary">Type</span>
                  <span className="font-medium">{ctx?.asset?.type || "-"}</span>
                </li>
                <li className="flex justify-between items-center p-4 px-6">
                  <span className="text-content-secondary">Status</span>
                  {ctx?.asset?.status ? (
                    <Badge variant="outline" className="text-content-primary border-border bg-canvas">{ctx.asset.status}</Badge>
                  ) : "-"}
                </li>
                <li className="flex justify-between p-4 px-6">
                  <span className="text-content-secondary">Last maintenance</span>
                  <span className="font-medium">{ctx?.asset?.lastMaintenance || "-"}</span>
                </li>
              </ul>
            </CardContent>
          </Card>
        </div>

        {/* Right Columns (History, Workload, SOP, Policy) */}
        <div className="lg:col-span-2 space-y-6">
          <div className="grid md:grid-cols-2 gap-6">
            
            {/* History & Workload */}
            <div className="space-y-6">
              <Card className="shadow-none border-border">
                <div className="p-6 pb-4 border-b border-border">
                  <h3 className="font-semibold text-content-primary">Relevant history</h3>
                </div>
                <CardContent className="p-4 space-y-3">
                  {ctx?.assetHistory?.map((hist) => (
                    <div key={hist.id} className="border border-border rounded-card p-3 flex gap-3 items-start bg-canvas">
                      <CheckCircle2 className="h-5 w-5 text-brand-green shrink-0 mt-0.5" />
                      <div>
                        <div className="text-caption font-mono text-content-secondary mb-0.5">{hist.id}</div>
                        <div className="text-small font-medium">{hist.title}</div>
                        <div className="text-caption text-content-secondary mt-1">{hist.status} · {hist.resolvedAgo}</div>
                      </div>
                    </div>
                  ))}
                  {!ctx?.assetHistory?.length && (
                    <div className="text-small text-content-secondary">No relevant history found.</div>
                  )}
                </CardContent>
              </Card>

              <Card className="shadow-none border-border">
                <div className="p-6 pb-4 border-b border-border">
                  <h3 className="font-semibold text-content-primary">Current workload</h3>
                </div>
                <CardContent className="p-0">
                  <ul className="divide-y divide-border text-small">
                    <li className="flex justify-between items-center p-4 px-6">
                      <div className="flex items-center gap-2">
                        <Users className="h-4 w-4 text-content-muted" />
                        <span className="font-medium">HVAC Maintenance</span>
                      </div>
                      <span className="text-content-secondary">3 open tasks</span>
                    </li>
                    <li className="flex justify-between items-center p-4 px-6">
                      <div className="flex items-center gap-2">
                        <User className="h-4 w-4 text-content-muted" />
                        <span className="font-medium">Ravi Kumar</span>
                      </div>
                      <Badge variant="secondary" className="bg-brand-green-soft text-brand-green-dark">Available</Badge>
                    </li>
                  </ul>
                </CardContent>
              </Card>
            </div>

            {/* SOP & Policy */}
            <div className="space-y-6">
              <Card className="shadow-none border-border">
                <div className="p-6 pb-4 border-b border-border">
                  <h3 className="font-semibold text-content-primary flex items-center gap-2">
                    <FileText className="h-5 w-5 text-brand-green" />
                    Relevant procedure
                  </h3>
                  <p className="text-small text-content-secondary mt-1">HVAC water-leak response</p>
                </div>
                <CardContent className="p-6">
                  <ul className="space-y-3 text-small">
                    {ctx?.relevantProcedures?.map((step, i) => (
                      <li key={i} className="flex gap-3">
                        <CheckCircle2 className="h-4 w-4 text-brand-green shrink-0 mt-0.5" />
                        <span className="text-content-primary leading-tight">{step}</span>
                      </li>
                    ))}
                    {!ctx?.relevantProcedures?.length && (
                       <span className="text-content-secondary leading-tight">No specific procedure found.</span>
                    )}
                  </ul>
                </CardContent>
              </Card>

              <Card className="shadow-none border-border">
                <div className="p-6 pb-4 border-b border-border">
                  <h3 className="font-semibold text-content-primary flex items-center gap-2">
                    <ShieldAlert className="h-5 w-5 text-brand-green" />
                    Policy
                  </h3>
                  <p className="text-small text-content-secondary mt-1">Occupied-room water leakage</p>
                </div>
                <CardContent className="p-6">
                  <div className="flex items-center gap-3 text-small font-medium text-content-primary">
                    <AlertCircle className="h-5 w-5 text-content-primary shrink-0" />
                    Supervisor approval required
                  </div>
                </CardContent>
              </Card>
            </div>
            
          </div>
        </div>
      </div>

      {/* Sticky Footer */}
      <div className="fixed bottom-0 right-0 left-0 md:left-64 bg-canvas/80 backdrop-blur-md border-t border-border p-4 sm:px-8 flex justify-between items-center">
        <div className="flex items-center gap-2 text-small text-content-secondary hidden sm:flex">
          <Info className="h-4 w-4" />
          Context is ready for decision review.
        </div>
        <div className="flex items-center gap-3 w-full sm:w-auto justify-end">
          <Button variant="outline" className="bg-surface">View Full Context</Button>
          <Button onClick={handleContinue} disabled={isContinuing}>
            {isContinuing && <Loader2 className="mr-2 h-4 w-4 animate-spin" />}
            Continue to Decision <ArrowRight className="ml-2 h-4 w-4" />
          </Button>
        </div>
      </div>
      
    </div>
  )
}
