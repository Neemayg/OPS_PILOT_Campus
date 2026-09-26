"use client"

import { useState, useRef, useEffect } from "react"
import { useOpsStore } from "@/domain/store"
import { Card, CardContent } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Input } from "@/components/ui/input"
import { ZoomIn, ZoomOut, Maximize, RotateCcw, Search, Filter, ArrowRight, Settings2, MapPin, User, Users, FileText, ShieldAlert, CheckCircle, AlertTriangle } from "lucide-react"
import Link from "next/link"


// Helper to calculate simple connections (A->B)
// For hackathon, we hardcode the layout of a single active incident, 
// but fill the nodes with actual live data from the store.
const NODE_WIDTH = 220;
const NODE_HEIGHT = 80;

type NodeType = "Incident" | "Location" | "Asset" | "Task" | "Person" | "Team" | "Policy" | "Outcome";

interface GraphNode {
  id: string;
  type: NodeType;
  label: string;
  subLabel?: string;
  x: number;
  y: number;
  dataRef?: any;
}

export default function OperationalGraphPage() {
  const incidents = useOpsStore(state => state.incidents)
  const tasks = useOpsStore(state => state.tasks)
  const outcomes = useOpsStore(state => state.outcomes)
  
  // Find primary incident to map
  const activeIncidentId = Object.keys(incidents)[0]
  const incident = activeIncidentId ? incidents[activeIncidentId] : null
  const task = incident?.taskId ? tasks[incident.taskId] : null
  const outcome = Object.values(outcomes).find(o => o.incidentId === activeIncidentId)

  // Construct Nodes dynamically based on the state of the active incident
  const nodes: GraphNode[] = []
  
  if (incident) {
    nodes.push({
      id: "inc", type: "Incident", label: incident.id, subLabel: incident.extractedSignal?.issue || "Incident",
      x: 0, y: 0, dataRef: incident
    })
    
    if (incident.context?.location) {
      nodes.push({
        id: "loc", type: "Location", label: incident.context.location.room, subLabel: incident.context.location.building,
        x: 300, y: -100, dataRef: incident.context.location
      })
    }
    
    if (incident.context?.asset) {
      nodes.push({
        id: "ast", type: "Asset", label: incident.context.asset.id, subLabel: incident.context.asset.type,
        x: 300, y: 100, dataRef: incident.context.asset
      })
    }

    if (task) {
      nodes.push({
        id: "tsk", type: "Task", label: task.id, subLabel: task.title,
        x: 600, y: 0, dataRef: task
      })
      
      nodes.push({
        id: "tech", type: "Person", label: "Ravi Kumar", subLabel: "Technician",
        x: 900, y: -100, dataRef: { id: "TECH-1", name: "Ravi Kumar" }
      })
      
      nodes.push({
        id: "team", type: "Team", label: "HVAC Maintenance", subLabel: "Internal Team",
        x: 900, y: 100, dataRef: { id: "TEAM-1", name: "HVAC Maintenance" }
      })
    }

    if (outcome) {
      nodes.push({
        id: "out", type: "Outcome", label: outcome.type, subLabel: outcome.summary,
        x: 1200, y: 0, dataRef: outcome
      })
    }
  }

  // Define edges
  const edges = [
    { from: "inc", to: "loc" },
    { from: "inc", to: "ast" },
    { from: "inc", to: "tsk" },
    { from: "tsk", to: "tech" },
    { from: "tsk", to: "team" },
    { from: "tsk", to: "out" },
  ].filter(e => nodes.find(n => n.id === e.from) && nodes.find(n => n.id === e.to))

  // Graph state
  const [scale, setScale] = useState(1)
  const [position, setPosition] = useState({ x: 50, y: typeof window !== "undefined" ? window.innerHeight / 2 - 100 : 300 })
  const [isDragging, setIsDragging] = useState(false)
  const [dragStart, setDragStart] = useState({ x: 0, y: 0 })
  const [selectedNode, setSelectedNode] = useState<GraphNode | null>(null)
  
  // Mounted check for window
  const [mounted, setMounted] = useState(false)
  useEffect(() => { setMounted(true) }, [])

  // Viewport interactions
  const handleWheel = (e: React.WheelEvent) => {
    e.preventDefault()
    if (e.ctrlKey || e.metaKey) {
      const zoomSensitivity = 0.001
      setScale(s => Math.min(Math.max(0.3, s - e.deltaY * zoomSensitivity), 3))
    } else {
      setPosition(p => ({ x: p.x - e.deltaX, y: p.y - e.deltaY }))
    }
  }
  
  const handleMouseDown = (e: React.MouseEvent) => {
    // Only drag on canvas background, not on nodes
    if ((e.target as HTMLElement).closest('.graph-node')) return;
    setIsDragging(true)
    setDragStart({ x: e.clientX - position.x, y: e.clientY - position.y })
  }
  
  const handleMouseMove = (e: React.MouseEvent) => {
    if (!isDragging) return
    setPosition({ x: e.clientX - dragStart.x, y: e.clientY - dragStart.y })
  }
  
  const handleMouseUp = () => setIsDragging(false)

  const handleZoomIn = () => setScale(s => Math.min(3, s + 0.2))
  const handleZoomOut = () => setScale(s => Math.max(0.3, s - 0.2))
  const handleReset = () => { setScale(1); setPosition({ x: 50, y: typeof window !== 'undefined' ? window.innerHeight / 2 - 100 : 300 }) }

  // Node rendering helpers
  const getNodeIcon = (type: NodeType) => {
    switch(type) {
      case "Incident": return <AlertTriangle className="h-4 w-4 text-warning-dark" />
      case "Location": return <MapPin className="h-4 w-4 text-content-muted" />
      case "Asset": return <Settings2 className="h-4 w-4 text-brand-green-dark" />
      case "Task": return <CheckCircle className="h-4 w-4 text-content-primary" />
      case "Person": return <User className="h-4 w-4 text-content-muted" />
      case "Team": return <Users className="h-4 w-4 text-content-muted" />
      case "Policy": return <ShieldAlert className="h-4 w-4 text-warning-dark" />
      case "Outcome": return <CheckCircle className="h-4 w-4 text-brand-green-dark" />
      default: return <FileText className="h-4 w-4 text-content-muted" />
    }
  }

  if (!mounted) return null;

  return (
    <div className="absolute inset-0 top-16 flex overflow-hidden bg-canvas">
      
      {/* Canvas */}
      <div 
        className="flex-1 relative cursor-grab active:cursor-grabbing overflow-hidden"
        onWheel={handleWheel}
        onMouseDown={handleMouseDown}
        onMouseMove={handleMouseMove}
        onMouseUp={handleMouseUp}
        onMouseLeave={handleMouseUp}
      >
        <div 
          className="absolute origin-top-left transition-transform duration-75"
          style={{ transform: `translate(${position.x}px, ${position.y}px) scale(${scale})` }}
        >
          {/* Edges */}
          <svg className="absolute inset-0 overflow-visible pointer-events-none" style={{ width: 0, height: 0 }}>
            {edges.map((e, i) => {
              const from = nodes.find(n => n.id === e.from)
              const to = nodes.find(n => n.id === e.to)
              if (!from || !to) return null;
              
              // Simple straight line from right center to left center
              const startX = from.x + NODE_WIDTH;
              const startY = from.y + NODE_HEIGHT / 2;
              const endX = to.x;
              const endY = to.y + NODE_HEIGHT / 2;
              
              return (
                <path 
                  key={i} 
                  d={`M ${startX} ${startY} C ${startX + 50} ${startY}, ${endX - 50} ${endY}, ${endX} ${endY}`} 
                  fill="none" 
                  stroke="var(--border)" 
                  strokeWidth="2" 
                />
              )
            })}
          </svg>

          {/* Nodes */}
          {nodes.map(n => (
            <div 
              key={n.id}
              className={`graph-node absolute bg-surface border rounded-card shadow-sm p-3 w-[220px] h-[80px] cursor-pointer transition-all ${
                selectedNode?.id === n.id ? 'border-brand-green ring-1 ring-brand-green' : 'border-border hover:border-content-muted'
              }`}
              style={{ left: n.x, top: n.y }}
              onClick={() => setSelectedNode(n)}
            >
              <div className="flex gap-2 items-center mb-1">
                {getNodeIcon(n.type)}
                <span className="text-caption font-semibold tracking-wide uppercase text-content-secondary">{n.type}</span>
              </div>
              <div className="text-small font-medium truncate">{n.label}</div>
              {n.subLabel && <div className="text-caption text-content-secondary truncate">{n.subLabel}</div>}
            </div>
          ))}
          
          {nodes.length === 0 && (
            <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 text-content-muted text-small text-center">
              No operational data available to map. <br/>Report an incident to begin.
            </div>
          )}
        </div>

        {/* Toolbar */}
        <div className="absolute top-4 left-4 right-4 flex justify-between pointer-events-none">
          <div className="flex gap-2 pointer-events-auto">
            <div className="bg-surface border border-border rounded-control p-1 flex gap-1 shadow-sm">
              <Button variant="ghost" size="icon" className="h-8 w-8" onClick={handleZoomIn} title="Zoom In"><ZoomIn className="h-4 w-4" /></Button>
              <Button variant="ghost" size="icon" className="h-8 w-8" onClick={handleZoomOut} title="Zoom Out"><ZoomOut className="h-4 w-4" /></Button>
              <Button variant="ghost" size="icon" className="h-8 w-8" onClick={handleReset} title="Reset View"><RotateCcw className="h-4 w-4" /></Button>
              <Button variant="ghost" size="icon" className="h-8 w-8" title="Fit View"><Maximize className="h-4 w-4" /></Button>
            </div>
          </div>
          <div className="flex gap-2 pointer-events-auto">
            <div className="relative">
              <Search className="absolute left-3 top-1/2 -translate-y-1/2 h-4 w-4 text-content-muted" />
              <Input className="pl-9 h-10 w-48 sm:w-64 bg-surface shadow-sm" placeholder="Search graph..." />
            </div>
            <Button variant="outline" className="bg-surface shadow-sm"><Filter className="h-4 w-4 mr-2" /> Filter</Button>
          </div>
        </div>
      </div>

      {/* Context Panel Drawer (Desktop Right, Mobile Bottom conceptually) */}
      {selectedNode && (
        <div className="w-80 bg-surface border-l border-border h-full overflow-y-auto flex flex-col z-10 shrink-0 shadow-xl hidden md:flex">
          <div className="p-4 border-b border-border flex justify-between items-center">
            <h2 className="font-semibold text-content-primary">Node Details</h2>
            <Button variant="ghost" size="sm" onClick={() => setSelectedNode(null)}>Close</Button>
          </div>
          <div className="p-6 flex-1 space-y-6">
            
            <div className="flex items-center gap-3">
               <div className="p-3 bg-canvas border border-border rounded-lg">
                 {getNodeIcon(selectedNode.type)}
               </div>
               <div>
                 <div className="text-caption font-semibold uppercase text-brand-green-dark">{selectedNode.type}</div>
                 <div className="text-body font-semibold">{selectedNode.label}</div>
               </div>
            </div>

            <div className="space-y-4 text-small">
              <h3 className="font-semibold border-b border-border pb-2">Properties</h3>
              <ul className="space-y-3 text-content-secondary">
                <li className="flex justify-between">
                  <span>Name</span>
                  <span className="font-medium text-content-primary truncate max-w-[150px]">{selectedNode.label}</span>
                </li>
                {selectedNode.subLabel && (
                  <li className="flex justify-between">
                    <span>Description</span>
                    <span className="font-medium text-content-primary truncate max-w-[150px]">{selectedNode.subLabel}</span>
                  </li>
                )}
                {selectedNode.type === "Incident" && (
                  <li className="flex justify-between">
                    <span>Status</span>
                    <span className="font-medium text-content-primary">{selectedNode.dataRef?.status}</span>
                  </li>
                )}
                {selectedNode.type === "Task" && (
                  <li className="flex justify-between">
                    <span>Status</span>
                    <span className="font-medium text-content-primary">{selectedNode.dataRef?.status}</span>
                  </li>
                )}
              </ul>
            </div>
            
            <div className="pt-4 space-y-3">
              {selectedNode.type === "Incident" && (
                <Button className="w-full" asChild>
                  <Link href={`/app/incidents/${selectedNode.dataRef.id}`}>Open Incident <ArrowRight className="ml-2 h-4 w-4" /></Link>
                </Button>
              )}
              {selectedNode.type === "Task" && (
                <Button className="w-full" asChild>
                  <Link href={`/app/tasks/${selectedNode.dataRef.id}`}>Open Task <ArrowRight className="ml-2 h-4 w-4" /></Link>
                </Button>
              )}
              {selectedNode.type === "Asset" && (
                <Button className="w-full" asChild>
                  <Link href={`/app/assets/${selectedNode.dataRef.id}`}>Open Asset Context <ArrowRight className="ml-2 h-4 w-4" /></Link>
                </Button>
              )}
            </div>

          </div>
        </div>
      )}

    </div>
  )
}
