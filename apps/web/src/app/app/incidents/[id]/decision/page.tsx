"use client"

import { useEffect, useState } from "react"
import { useParams, useRouter } from "next/navigation"
import Link from "next/link"
import { ChevronRight, ShieldCheck, Info, Loader2 } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { useOpsStore } from "@/domain/store"

export default function DecisionPage() {
  const router = useRouter()
  const params = useParams()
  const id = params.id as string
  
  const incident = useOpsStore(state => state.incidents[id])
  const approveDecision = useOpsStore(state => state.approveDecision)

  const [isApproving, setIsApproving] = useState(false)
  const [selectedTechnician, setSelectedTechnician] = useState("TECH-1")

  // Redirect if not found
  useEffect(() => {
    if (!incident) {
      router.push("/app")
    }
  }, [incident, router])

  if (!incident) return null
  
  const decision = incident.decision
  const signal = incident.extractedSignal

  const handleApprove = () => {
    if (!decision) return;
    setIsApproving(true)
    setTimeout(() => {
      try {
        approveDecision(id, decision.recommendedPriority, decision.recommendedTeamId, selectedTechnician)
        router.push(`/app/incidents/${id}`)
      } catch(err) {
        console.error(err)
        setIsApproving(false)
      }
    }, 800)
  }

  return (
    <div className="max-w-7xl mx-auto space-y-8 pb-20">
      
      {/* Breadcrumb */}
      <nav className="flex items-center text-small text-content-secondary gap-2 mb-4">
        <Link href="/app/incidents" className="hover:text-content-primary transition-colors">Incidents</Link>
        <ChevronRight className="h-4 w-4" />
        <Link href={`/app/incidents/${id}`} className="hover:text-content-primary transition-colors">{id}</Link>
        <ChevronRight className="h-4 w-4" />
        <span className="text-content-primary font-medium">Decision</span>
      </nav>

      {/* Header */}
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
        <div>
          <div className="flex items-center gap-3 mb-1">
            <span className="font-mono text-small text-content-secondary">{id}</span>
          </div>
          <h1 className="text-h1 font-semibold text-content-primary">OpsPilot Decision</h1>
        </div>
        
        <div className="flex gap-2 items-center flex-wrap">
          <Badge variant="outline" className="bg-canvas border-border text-content-primary py-1 px-3">
            {signal?.issue || "Issue"} in {incident.context?.location?.room || "Room"}
          </Badge>
          <Badge variant="outline" className="bg-canvas border-border text-content-primary font-mono py-1 px-3">{id}</Badge>
          <Badge variant="secondary" className="bg-brand-green-soft text-brand-green-dark py-1 px-3">Awaiting Approval</Badge>
          <Badge variant="destructive" className="bg-error-surface text-error border-error-surface py-1 px-3">{decision?.recommendedPriority || "P1"}</Badge>
        </div>
      </div>

      <div className="grid md:grid-cols-3 gap-8">
        
        <div className="md:col-span-2 space-y-8">
          {/* Recommendation */}
          <Card className="shadow-none border-border">
            <div className="p-6 pb-4 border-b border-border flex items-center justify-between">
              <h2 className="text-h3 font-semibold flex items-center gap-2">
                <ShieldCheck className="h-5 w-5 text-brand-green" />
                Recommendation
              </h2>
              <span className="text-small text-content-secondary">Structured operational decision for supervisor review.</span>
            </div>
            
            <CardContent className="p-0">
              <ul className="divide-y divide-border text-small">
                <li className="flex justify-between p-4 px-6">
                  <span className="text-content-secondary">Recommended Priority</span>
                  <span className="font-medium">{decision?.recommendedPriority || "-"}</span>
                </li>
                <li className="flex justify-between p-4 px-6">
                  <span className="text-content-secondary">Recommended Team</span>
                  <span className="font-medium">HVAC Maintenance</span>
                </li>
                <li className="flex justify-between p-4 px-6">
                  <span className="text-content-secondary">Recommended Technician</span>
                  <span className="font-medium">Ravi Kumar</span>
                </li>
                <li className="flex justify-between p-4 px-6">
                  <span className="text-content-secondary">Escalation</span>
                  <span className="font-medium">{decision?.escalationRequired ? "Required" : "Not required"}</span>
                </li>
                <li className="flex justify-between p-4 px-6">
                  <span className="text-content-secondary">Approval</span>
                  <span className="font-medium">{decision?.approvalRequired ? "Required" : "Not required"}</span>
                </li>
                <li className="flex justify-between items-center p-4 px-6">
                  <span className="text-content-secondary">Confidence</span>
                  <div className="flex items-center gap-3">
                    <div className="w-24 h-1.5 bg-brand-green-soft rounded-full overflow-hidden">
                      <div className="w-[91%] h-full bg-brand-green" style={{width: `${decision?.confidence || 0}%`}}></div>
                    </div>
                    <span className="font-medium">{decision?.confidence || 0}%</span>
                  </div>
                </li>
              </ul>
              
              {decision?.policyResult && (
                <div className="m-6 p-4 bg-brand-green-soft/30 rounded-card border border-brand-green-soft">
                  <div className="flex items-center gap-2 text-small font-medium text-content-primary mb-1">
                    <ShieldCheck className="h-4 w-4" />
                    Policy result
                  </div>
                  <div className="text-small font-semibold mb-1">
                    {decision.policyResult.requiresSupervisorApproval ? "Supervisor approval required" : "Auto-dispatch enabled"}
                  </div>
                  <div className="text-small text-content-secondary">{decision.policyResult.message}</div>
                </div>
              )}

              <div className="p-6 pt-0">
                <h3 className="text-small font-semibold mb-1">Rationale</h3>
                <p className="text-small text-content-secondary leading-relaxed">
                  {decision?.rationale || "No rationale provided."}
                </p>
              </div>
            </CardContent>
          </Card>

          {/* Manual override */}
          <Card className="shadow-none border-border">
            <div className="p-6 pb-4 border-b border-border">
              <h2 className="text-h3 font-semibold">Manual override</h2>
              <p className="text-small text-content-secondary mt-1">Change the recommended technician if operational circumstances require it.</p>
            </div>
            <CardContent className="p-6">
              <div className="grid grid-cols-[200px_1fr] gap-6">
                <div>
                  <label className="text-small font-medium mb-2 block">Technician</label>
                  <select 
                    className="w-full h-9 rounded-control border border-border bg-surface px-3 py-1 text-small focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-brand-green"
                    value={selectedTechnician}
                    onChange={(e) => setSelectedTechnician(e.target.value)}
                  >
                    <option value="TECH-1">Ravi Kumar</option>
                    <option value="TECH-2">Aisha Khan</option>
                    <option value="TECH-3">Other Available</option>
                  </select>
                </div>
                <div>
                  <label className="text-small font-medium mb-2 block flex justify-between">
                    <span>Reason</span>
                    <span className="text-content-muted font-normal">(optional)</span>
                  </label>
                  <Input placeholder="Why are you changing this recommendation?" />
                </div>
              </div>
              
              <div className="flex items-center gap-2 mt-6 text-small text-content-secondary">
                <Info className="h-4 w-4" />
                The final decision will be recorded with your name and timestamp.
              </div>
            </CardContent>
          </Card>
        </div>

        {/* Right side context */}
        <div>
          <Card className="shadow-none border-border sticky top-24">
            <div className="p-6 pb-4 border-b border-border">
              <h3 className="font-semibold text-content-primary">Why did OpsPilot decide this?</h3>
              <p className="text-small text-content-secondary mt-1">Concise operational context and evidence behind the recommendation.</p>
            </div>
            <CardContent className="p-0">
              <div className="divide-y divide-border">
                <div className="p-4 px-6">
                  <h4 className="text-caption font-semibold tracking-wide uppercase text-brand-green-dark mb-2">Signal</h4>
                  <p className="text-small">{signal?.issue || "Issue"} in {incident.context?.location?.room || "Location"}</p>
                </div>
                <div className="p-4 px-6">
                  <h4 className="text-caption font-semibold tracking-wide uppercase text-brand-green-dark mb-2">Context</h4>
                  <p className="text-small">
                    {incident.context?.asset?.id} · {incident.context?.assetHistory?.length || 0} similar incidents · Tech available · Capacity available
                  </p>
                </div>
                <div className="p-4 px-6">
                  <h4 className="text-caption font-semibold tracking-wide uppercase text-brand-green-dark mb-2">Decision</h4>
                  <p className="text-small">{decision?.recommendedPriority} · HVAC Maintenance · Ravi Kumar</p>
                </div>
                <div className="p-4 px-6">
                  <h4 className="text-caption font-semibold tracking-wide uppercase text-brand-green-dark mb-2">Policy</h4>
                  <p className="text-small">{decision?.policyResult?.ruleMatched || "-"}</p>
                </div>
                <div className="p-4 px-6">
                  <h4 className="text-caption font-semibold tracking-wide uppercase text-brand-green-dark mb-2">Evidence</h4>
                  <p className="text-small">Asset history and current team availability</p>
                </div>
                <div className="p-4 px-6 flex justify-between">
                  <h4 className="text-caption font-semibold tracking-wide uppercase text-brand-green-dark">Confidence</h4>
                  <span className="text-small font-medium">{decision?.confidence || 0}% · High</span>
                </div>
              </div>
            </CardContent>
          </Card>
        </div>
      </div>

      {/* Sticky Footer */}
      <div className="fixed bottom-0 right-0 left-0 md:left-64 bg-canvas/80 backdrop-blur-md border-t border-border p-4 sm:px-8 flex justify-between items-center">
        <div className="flex items-center gap-2 text-small text-content-secondary hidden sm:flex">
          <Info className="h-4 w-4" />
          Awaiting approval · Priya Sharma · Today, {new Date().toLocaleTimeString([], {hour: '2-digit', minute:'2-digit'})}
        </div>
        <div className="flex items-center gap-3 w-full sm:w-auto justify-end">
          <Button variant="ghost" className="text-error hover:text-error/90 hover:bg-error-surface">Reject Recommendation</Button>
          <Button variant="outline" className="bg-surface">Why This Decision?</Button>
          <Button variant="outline" className="bg-surface">Edit Decision</Button>
          <Button onClick={handleApprove} disabled={isApproving}>
            {isApproving && <Loader2 className="mr-2 h-4 w-4 animate-spin" />}
            Review & Approve
          </Button>
        </div>
      </div>

    </div>
  )
}
