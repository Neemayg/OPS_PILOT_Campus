"use client"

import { useOpsStore } from "@/domain/store"
import Link from "next/link"
import { ArrowRight, MapPin, Clock, CheckCircle2, AlertTriangle, PlayCircle } from "lucide-react"
import { Badge } from "@/components/ui/badge"
import { Card } from "@/components/ui/card"
import { Button } from "@/components/ui/button"

export default function TechnicianHome() {
  const tasks = useOpsStore(state => Object.values(state.tasks))
  
  // Assuming the user is TECH-1 (Ravi Kumar)
  const myTasks = tasks.filter(t => t.assigneeId === "TECH-1")

  return (
    <div className="max-w-3xl mx-auto space-y-6 pb-20 p-4 sm:p-0">
      
      {/* Header */}
      <div>
        <h1 className="text-h2 font-semibold text-content-primary">My Work</h1>
        <p className="text-small text-content-secondary mt-1">Hello, Ravi Kumar</p>
      </div>

      <div className="space-y-4">
        {myTasks.length === 0 ? (
          <Card className="p-6 border-border text-center">
            <p className="text-small text-content-secondary">No tasks assigned to you right now.</p>
          </Card>
        ) : (
          myTasks.map(task => {
            const isUrgent = task.status === "Assigned" || task.status === "In Progress" || task.status === "Accepted";
            const incidentId = task.incidentId;
            const incident = useOpsStore.getState().incidents[incidentId]; // Not reactive to incident changes, but fine for list static info
            const priority = incident?.priority || "P1";
            const locationStr = incident?.context?.location ? `${incident.context.location.building} · ${incident.context.location.room}` : "Unknown location";

            return (
              <Card key={task.id} className="p-4 border-border shadow-sm flex flex-col gap-4">
                <div className="flex justify-between items-start">
                  <div>
                    <div className="flex items-center gap-2 mb-2">
                      <span className="font-mono text-small font-medium text-content-secondary">{task.id}</span>
                      <Badge variant={priority === "P1" || priority === "P2" ? "destructive" : "secondary"} 
                             className={priority === "P1" ? "bg-error-surface text-error border-error-surface" : ""}>
                        {priority}
                      </Badge>
                      <Badge variant="outline" className="bg-canvas border-border text-content-primary">
                        {task.status}
                      </Badge>
                    </div>
                    <h3 className="text-body font-semibold">{task.title}</h3>
                  </div>
                </div>

                <div className="flex flex-col gap-2 text-small text-content-secondary">
                  <span className="flex items-center gap-1.5"><MapPin className="h-4 w-4 shrink-0" /> {locationStr}</span>
                  {isUrgent && (
                    <span className="flex items-center gap-1.5 text-warning font-medium"><Clock className="h-4 w-4 shrink-0" /> SLA: Due in 42 min</span>
                  )}
                </div>
                
                <div className="pt-2 border-t border-border flex justify-end">
                  <Button asChild className="w-full sm:w-auto">
                    <Link href={`/app/tasks/${task.id}`}>
                      Open Task <ArrowRight className="ml-2 h-4 w-4" />
                    </Link>
                  </Button>
                </div>
              </Card>
            )
          })
        )}
      </div>

    </div>
  )
}
