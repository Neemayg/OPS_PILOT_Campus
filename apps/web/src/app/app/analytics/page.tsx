"use client"

import { useOpsStore } from "@/domain/store"
import { Card, CardContent } from "@/components/ui/card"
import { Badge } from "@/components/ui/badge"
import { BarChart, Activity, Clock, ShieldAlert, CheckCircle, RefreshCcw, AlertTriangle, Briefcase, Filter } from "lucide-react"
import Link from "next/link"
import { Incident } from "@/domain/models"

// Derived Data Functions
const getIncidentMetrics = (incidents: Incident[]) => {
  const total = incidents.length;
  const open = incidents.filter(i => i.status !== "CLOSED" && i.status !== "RESOLVED").length;
  const resolved = incidents.filter(i => i.status === "RESOLVED" || i.status === "CLOSED").length;
  
  // Rework logic based on events
  const reworkCount = incidents.filter(i => i.events.some(e => e.type === "VERIFICATION_FAILED")).length;
  const reworkRate = total > 0 ? Math.round((reworkCount / total) * 100) : 0;
  
  // Resolution Time (from NEW to RESOLUTION_CONFIRMED)
  let totalResTime = 0;
  let resolvedCount = 0;
  incidents.forEach(inc => {
    const start = inc.events.find(e => e.type === "SIGNAL_RECEIVED")?.timestamp || inc.createdAt;
    const end = inc.events.find(e => e.type === "RESOLUTION_CONFIRMED")?.timestamp;
    if (start && end) {
      totalResTime += (new Date(end).getTime() - new Date(start).getTime());
      resolvedCount++;
    }
  });
  
  const avgResolutionTimeMs = resolvedCount > 0 ? totalResTime / resolvedCount : 0;
  let avgResolutionText = "N/A";
  if (avgResolutionTimeMs > 0) {
    const mins = Math.round(avgResolutionTimeMs / 60000);
    avgResolutionText = mins < 60 ? `${mins}m` : `${Math.floor(mins/60)}h ${mins%60}m`;
  }

  return { total, open, resolved, reworkCount, reworkRate, avgResolutionText };
}

const getTaskMetrics = (tasks: any[]) => {
  const total = tasks.length;
  const completed = tasks.filter(t => t.status === "Completed").length;
  const completionRate = total > 0 ? Math.round((completed / total) * 100) : 0;
  return { total, completed, completionRate };
}

export default function AnalyticsPage() {
  const incidentsObj = useOpsStore(state => state.incidents)
  const tasksObj = useOpsStore(state => state.tasks)
  const outcomesObj = useOpsStore(state => state.outcomes)

  const incidents = Object.values(incidentsObj)
  const tasks = Object.values(tasksObj)
  const outcomes = Object.values(outcomesObj)

  const { total, open, resolved, reworkCount, reworkRate, avgResolutionText } = getIncidentMetrics(incidents)
  const { total: taskTotal, completionRate } = getTaskMetrics(tasks)

  const hasEnoughData = total >= 5;

  return (
    <div className="max-w-7xl mx-auto space-y-8 pb-24">
      <header className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
        <div>
          <h1 className="text-h1 font-semibold text-content-primary">Operational Analytics</h1>
          <p className="text-small text-content-secondary mt-1">Derived from real-time operational memory.</p>
        </div>
        <div className="flex items-center gap-3">
          <Badge variant="outline" className="bg-canvas border-border text-content-primary">
            <Filter className="mr-1.5 h-3 w-3" /> Last 7 Days
          </Badge>
        </div>
      </header>

      {/* KPI Row */}
      <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
        <Card className="shadow-none border-border">
          <CardContent className="p-4">
            <p className="text-small font-medium text-content-secondary flex items-center gap-2 mb-2">
              <Activity className="h-4 w-4" /> Incident Volume
            </p>
            <div className="flex items-end justify-between">
              <p className="text-h2 font-semibold text-content-primary">{total}</p>
              <span className="text-small text-content-muted">{open} open</span>
            </div>
          </CardContent>
        </Card>
        
        <Card className="shadow-none border-border">
          <CardContent className="p-4">
            <p className="text-small font-medium text-content-secondary flex items-center gap-2 mb-2">
              <Clock className="h-4 w-4" /> Avg Resolution
            </p>
            <div className="flex items-end justify-between">
              <p className="text-h2 font-semibold text-content-primary">{avgResolutionText}</p>
            </div>
          </CardContent>
        </Card>
        
        <Card className="shadow-none border-border">
          <CardContent className="p-4">
            <p className="text-small font-medium text-content-secondary flex items-center gap-2 mb-2">
              <CheckCircle className="h-4 w-4" /> Task Completion
            </p>
            <div className="flex items-end justify-between">
              <p className="text-h2 font-semibold text-content-primary">{completionRate}%</p>
              <span className="text-small text-content-muted">{taskTotal} tasks</span>
            </div>
          </CardContent>
        </Card>
        
        <Card className="shadow-none border-border">
          <CardContent className="p-4">
            <p className="text-small font-medium text-content-secondary flex items-center gap-2 mb-2">
              <RefreshCcw className="h-4 w-4" /> Rework Rate
            </p>
            <div className="flex items-end justify-between">
              <p className="text-h2 font-semibold text-content-primary">{reworkRate}%</p>
              <span className="text-small text-content-muted">{reworkCount} instances</span>
            </div>
          </CardContent>
        </Card>
      </div>

      <div className="grid md:grid-cols-2 gap-6">
        
        {/* Verification Outcomes */}
        <Card className="shadow-none border-border">
          <div className="p-6 pb-4 border-b border-border">
            <h3 className="font-semibold text-content-primary">Verification Outcomes</h3>
          </div>
          <CardContent className="p-6">
            {outcomes.length === 0 ? (
              <div className="text-small text-content-secondary py-12 text-center bg-canvas rounded-card border border-border border-dashed">
                No verification outcomes recorded yet.
              </div>
            ) : (
              <div className="space-y-4">
                {outcomes.map(o => (
                  <div key={o.id} className="flex justify-between items-center bg-surface p-3 border border-border rounded-control">
                    <div>
                      <div className="font-medium text-small text-content-primary mb-1">
                        <Link href={`/app/incidents/${o.incidentId}`} className="hover:underline">{o.incidentId}</Link>
                        <span className="text-content-secondary mx-2">·</span>
                        <span className="text-content-secondary">{o.summary}</span>
                      </div>
                      <div className="text-caption text-content-muted">Verified by {o.verifiedBy}</div>
                    </div>
                    <Badge variant={o.type === "RESOLVED" ? "secondary" : "destructive"} 
                           className={o.type === "RESOLVED" ? "bg-brand-green-soft text-brand-green-dark" : "bg-warning-surface text-warning-dark border-warning-surface"}>
                      {o.type.replace("_", " ")}
                    </Badge>
                  </div>
                ))}
              </div>
            )}
          </CardContent>
        </Card>

        {/* Operational Trends */}
        <Card className="shadow-none border-border">
          <div className="p-6 pb-4 border-b border-border flex justify-between items-center">
            <h3 className="font-semibold text-content-primary">Asset & Team Trends</h3>
          </div>
          <CardContent className="p-6">
            {!hasEnoughData ? (
              <div className="text-small text-content-secondary py-12 text-center bg-canvas rounded-card border border-border border-dashed flex flex-col items-center justify-center">
                <BarChart className="h-6 w-6 text-content-muted mb-2 opacity-50" />
                <p>Insufficient operational history for trend analysis.</p>
                <p className="text-caption mt-1">Requires more incident volume to calculate reliability and workload trends.</p>
              </div>
            ) : (
               <div className="text-small text-content-secondary py-12 text-center bg-canvas rounded-card border border-border">
                 Charts would render here for high-volume datasets.
               </div>
            )}
            
            <div className="mt-6 space-y-3">
              <h4 className="text-caption font-semibold tracking-wide uppercase text-content-secondary">Current Highlights</h4>
              <div className="bg-warning-surface/30 p-3 rounded-control border border-warning-surface flex gap-3 text-small items-center">
                <AlertTriangle className="h-4 w-4 text-warning-dark shrink-0" />
                <div><span className="font-medium text-warning-dark">AC-204</span> is showing repeat incidents requiring HVAC Maintenance.</div>
              </div>
              <div className="bg-surface p-3 rounded-control border border-border flex gap-3 text-small items-center">
                <Briefcase className="h-4 w-4 text-content-muted shrink-0" />
                <div><span className="font-medium text-content-primary">Ravi Kumar</span> has completed 100% of assigned SLA tasks on time.</div>
              </div>
            </div>
          </CardContent>
        </Card>
        
      </div>
      
    </div>
  )
}
