"use client"

import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent } from "@/components/ui/card"
import { AlertTriangle, MapPin, Clock, ArrowRight, Layers, CheckCircle, RefreshCcw, Loader2 } from "lucide-react"
import Link from "next/link"
import { useOpsStore } from "@/domain/store"
import { useEffect, useState } from "react"

export default function AppOverview() {
  const incidents = useOpsStore(state => state.incidents)
  
  // Find any active incidents needing attention (for demo, just OP-2048 if it exists)
  const incidentIds = Object.keys(incidents)
  const activeIncidentId = incidentIds.length > 0 ? incidentIds[incidentIds.length - 1] : null
  const activeIncident = activeIncidentId ? incidents[activeIncidentId] : null
  
  // Hydration fix for zustand persist (optional, but good practice to avoid mismatch)
  const [isHydrated, setIsHydrated] = useState(false)
  useEffect(() => setIsHydrated(true), [])
  
  const resetDemo = useOpsStore(state => state.resetDemo)

  return (
    <div className="space-y-8 max-w-7xl mx-auto pb-20">
      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
        <div>
          <h1 className="text-h1 font-semibold text-content-primary">Operations Overview</h1>
          <p className="text-body text-content-secondary mt-1">What needs attention right now?</p>
        </div>
        <div className="flex items-center gap-3">
          <Button variant="ghost" onClick={resetDemo} className="text-content-muted hover:text-error text-small" title="Reset Demo Data">
            RESET DEMO
          </Button>
          <Button variant="outline" asChild>
            <Link href="/app/incidents">View Incidents</Link>
          </Button>
          <Button asChild>
            <Link href="/app/incidents/report">+ Report Incident</Link>
          </Button>
        </div>
      </div>

      {/* KPI Cards */}
      <div className="grid grid-cols-2 md:grid-cols-5 gap-4">
        <Card className="p-4 shadow-none border-border">
          <p className="text-small font-medium text-content-secondary mb-1">Open</p>
          <p className="text-h2 font-semibold">12</p>
        </Card>
        <Card className="p-4 shadow-none border-border">
          <p className="text-small font-medium text-content-secondary mb-1">At Risk</p>
          <p className="text-h2 font-semibold text-error">3</p>
        </Card>
        <Card className="p-4 shadow-none border-border">
          <p className="text-small font-medium text-content-secondary mb-1">In Progress</p>
          <p className="text-h2 font-semibold">5</p>
        </Card>
        <Card className="p-4 shadow-none border-border">
          <p className="text-small font-medium text-content-secondary mb-1">Awaiting Verification</p>
          <p className="text-h2 font-semibold">2</p>
        </Card>
        <Card className="p-4 shadow-none border-border">
          <p className="text-small font-medium text-content-secondary mb-1">Resolved Today</p>
          <p className="text-h2 font-semibold text-brand-green-dark">7</p>
        </Card>
      </div>

      {/* Attention Required */}
      <div className="space-y-4">
        <div className="flex justify-between items-end">
          <h2 className="text-h2 font-semibold">Attention Required</h2>
          <span className="text-small text-content-secondary">{activeIncident ? "1 incident needs action" : "No immediate actions required"}</span>
        </div>
        
        {isHydrated && activeIncident ? (
          <Card className="p-6 border-border shadow-sm flex flex-col sm:flex-row sm:items-center justify-between gap-6 hover:border-brand-green/30 transition-colors">
            <div className="flex items-start gap-4">
              <div className="bg-warning-surface text-warning p-2 rounded-lg mt-1">
                <AlertTriangle className="h-5 w-5" />
              </div>
              <div>
                <div className="flex items-center gap-2 mb-2">
                  <span className="font-mono text-small text-content-secondary">{activeIncident.id}</span>
                  {activeIncident.priority && (
                    <Badge variant="warning" className="bg-error-surface text-error border-error-surface">{activeIncident.priority}</Badge>
                  )}
                  <Badge variant="secondary">{activeIncident.status}</Badge>
                </div>
                <h3 className="text-h3 font-semibold mb-3">
                  {activeIncident.extractedSignal?.issue ? `${activeIncident.extractedSignal.issue} in ${activeIncident.extractedSignal.asset}` : "New Signal Reported"}
                </h3>
                <div className="flex flex-wrap items-center gap-4 text-small text-content-secondary">
                  <span className="flex items-center gap-1.5"><MapPin className="h-4 w-4" /> {activeIncident.extractedSignal?.location || "Unknown Location"}</span>
                  <span className="flex items-center gap-1.5 text-error font-medium"><Clock className="h-4 w-4" /> Due in 42 min</span>
                </div>
              </div>
            </div>
            <Button className="shrink-0" asChild>
              <Link href={`/app/incidents/${activeIncident.id}`}>
                Open Incident <ArrowRight className="ml-2 h-4 w-4" />
              </Link>
            </Button>
          </Card>
        ) : (
          <Card className="p-6 border-border shadow-sm flex items-center justify-center text-content-secondary text-small bg-surface/50">
            {isHydrated ? "No active incidents. You can report a new one." : <Loader2 className="animate-spin h-5 w-5" />}
          </Card>
        )}
      </div>

      {/* Two Column Layout */}
      <div className="grid md:grid-cols-2 gap-6">
        <div className="space-y-6">
          <Card className="shadow-none border-border">
            <div className="p-6 pb-4 border-b border-border">
              <h3 className="font-semibold">Operational Signals</h3>
            </div>
            <CardContent className="p-0">
              <ul className="divide-y divide-border">
                <li className="p-4 px-6 flex items-center gap-3 text-small">
                  <Layers className="h-5 w-5 text-content-muted" />
                  <span>2 similar incidents on AC-204</span>
                </li>
                <li className="p-4 px-6 flex items-center gap-3 text-small">
                  <CheckCircle className="h-5 w-5 text-brand-green" />
                  <span>HVAC capacity available</span>
                </li>
              </ul>
            </CardContent>
          </Card>

          <Card className="shadow-none border-border">
            <div className="p-6 pb-4 border-b border-border">
              <h3 className="font-semibold">Recurring Issues</h3>
            </div>
            <CardContent className="p-0">
              <ul className="divide-y divide-border">
                <li className="p-4 px-6 flex items-center justify-between text-small">
                  <div className="flex items-center gap-3">
                    <RefreshCcw className="h-5 w-5 text-content-muted" />
                    <span>AC-204</span>
                  </div>
                  <span className="text-content-secondary">2 incidents</span>
                </li>
              </ul>
            </CardContent>
          </Card>
        </div>

        <div className="space-y-6">
          <Card className="shadow-none border-border">
            <div className="p-6 pb-4 border-b border-border">
              <h3 className="font-semibold">Recent Activity</h3>
            </div>
            <CardContent className="p-0">
              <ul className="divide-y divide-border">
                {activeIncident?.events.slice(-2).reverse().map(evt => (
                  <li key={evt.id} className="p-4 px-6 flex items-start gap-4">
                    <span className="font-mono text-caption text-content-muted mt-1 whitespace-nowrap">
                      {new Date(evt.timestamp).toLocaleTimeString([], {hour: '2-digit', minute:'2-digit'})}
                    </span>
                    <p className="text-small">{evt.description}</p>
                  </li>
                ))}
                {!activeIncident && (
                  <li className="p-4 px-6 text-small text-content-muted">No recent activity</li>
                )}
              </ul>
            </CardContent>
          </Card>

          <Card className="shadow-none border-border">
            <div className="p-6 pb-4 border-b border-border flex justify-between items-center">
              <h3 className="font-semibold">SLA Risks</h3>
            </div>
            <CardContent className="p-0">
              <ul className="divide-y divide-border">
                <li className="p-4 px-6 flex items-center justify-between text-small">
                  <div className="flex items-center gap-3">
                    <Clock className="h-5 w-5 text-error" />
                    <span className="font-mono">TASK-812</span>
                  </div>
                  <span className="text-error font-medium">At risk</span>
                </li>
              </ul>
            </CardContent>
          </Card>
        </div>
      </div>
    </div>
  )
}
