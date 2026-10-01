"use client"

import { useState, useEffect, useCallback } from "react"
import { Card } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Input } from "@/components/ui/input"
import {
  ZoomIn, ZoomOut, Maximize, RotateCcw, Search, Filter, ArrowRight,
  Settings2, MapPin, User, Users, FileText, ShieldAlert, CheckCircle,
  AlertTriangle, Loader2, RefreshCw
} from "lucide-react"
import Link from "next/link"
import {
  IncidentApi, TaskApi, ContextApi, OutcomeApi,
  BackendIncident, BackendTask, BackendContext, BackendOutcome, isApiError
} from "@/domain/api/client"

const NODE_WIDTH = 220
const NODE_HEIGHT = 80

type NodeType = "Incident" | "Location" | "Asset" | "Task" | "Person" | "Outcome"

interface GraphNode {
  id: string
  type: NodeType
  label: string
  subLabel?: string
  x: number
  y: number
  dataRef?: any
}

export default function OperationalGraphPage() {
  const [incidents, setIncidents] = useState<BackendIncident[]>([])
  const [tasks, setTasks]         = useState<BackendTask[]>([])
  const [selectedIncidentId, setSelectedIncidentId] = useState<string | null>(null)
  const [contextMap, setContextMap] = useState<Record<string, BackendContext>>({})
  const [outcomeMap, setOutcomeMap] = useState<Record<string, BackendOutcome>>({})
  const [loading, setLoading]     = useState(true)
  const [error, setError]         = useState<string | null>(null)

  const [scale, setScale] = useState(1)
  const [position, setPosition] = useState({ x: 50, y: 200 })
  const [isDragging, setIsDragging] = useState(false)
  const [dragStart, setDragStart] = useState({ x: 0, y: 0 })
  const [selectedNode, setSelectedNode] = useState<GraphNode | null>(null)
  const [mounted, setMounted] = useState(false)

  useEffect(() => { setMounted(true) }, [])

  // Fetch context and outcome for selected incident
  const loadIncidentContextAndOutcome = async (incId: string) => {
    try {
      const ctx = await ContextApi.get(incId).catch(() => ContextApi.trigger(incId).catch(() => null))
      if (ctx) setContextMap(prev => ({ ...prev, [incId]: ctx }))
    } catch { /* context optional */ }

    try {
      const out = await OutcomeApi.getForIncident(incId)
      if (out) setOutcomeMap(prev => ({ ...prev, [incId]: out }))
    } catch { /* outcome optional */ }
  }

  const fetchData = useCallback(async () => {
    setLoading(true); setError(null)
    try {
      const [incList, taskList] = await Promise.all([
        IncidentApi.list(),
        TaskApi.list(),
      ])
      const incs = incList.incidents || []
      const tsks = Array.isArray(taskList) ? taskList : []
      setIncidents(incs)
      setTasks(tsks)

      if (incs.length > 0) {
        // Prefer incident with full resolution (e.g. OP-112484) or first incident
        const primary = incs.find(i => i.id === "OP-112484") || incs[0]
        setSelectedIncidentId(primary.id)
        loadIncidentContextAndOutcome(primary.id)
      }
    } catch (e) {
      setError(isApiError(e) ? e.message : "Could not load graph data from backend.")
    } finally { setLoading(false) }
  }, [])

  useEffect(() => { fetchData() }, [fetchData])

  const handleIncidentSelect = (incId: string) => {
    setSelectedIncidentId(incId)
    loadIncidentContextAndOutcome(incId)
  }

  // Active Incident for graph visualization
  const activeIncident = incidents.find(i => i.id === selectedIncidentId) || incidents[0] || null
  const activeTask = activeIncident ? tasks.find(t => t.incident_id === activeIncident.id) || null : null
  const activeContext = activeIncident ? contextMap[activeIncident.id] : null
  const activeOutcome = activeIncident ? outcomeMap[activeIncident.id] : null

  // Construct Graph Nodes dynamically from backend objects
  const nodes: GraphNode[] = []

  if (activeIncident) {
    const signalText = activeIncident.signal || activeIncident.raw_signal || "Incident Signal"

    // 1. Incident node
    nodes.push({
      id: `inc-${activeIncident.id}`,
      type: "Incident",
      label: activeIncident.id,
      subLabel: signalText.slice(0, 28) + (signalText.length > 28 ? "…" : ""),
      x: 50,
      y: 180,
      dataRef: activeIncident,
    })

    // 2. Location node
    const locId = activeContext?.location?.id || activeIncident.location_id || "LOC-ROOM-204"
    const locName = activeContext?.location?.name || (activeIncident.location_id ? `Location ${activeIncident.location_id}` : "Science Building R-204")
    const locBldg = activeContext?.location?.building || "Main Campus Zone"

    nodes.push({
      id: `loc-${activeIncident.id}`,
      type: "Location",
      label: locName,
      subLabel: locBldg,
      x: 380,
      y: 50,
      dataRef: activeContext?.location || { id: locId, name: locName, building: locBldg },
    })

    // 3. Asset node
    const astId = activeContext?.asset?.id || activeIncident.asset_id || "AST-HVAC-204"
    const astName = activeContext?.asset?.name || (activeIncident.asset_id ? `Asset ${activeIncident.asset_id}` : "HVAC Unit 204")
    const astType = activeContext?.asset?.asset_type || "Mechanical Equipment"

    nodes.push({
      id: `ast-${activeIncident.id}`,
      type: "Asset",
      label: astName,
      subLabel: astType,
      x: 380,
      y: 310,
      dataRef: activeContext?.asset || { id: astId, name: astName, asset_type: astType },
    })

    // 4. Task node
    const taskId = activeTask?.id || `TSK-${activeIncident.id.replace("OP-", "")}`
    const taskTitle = activeTask?.title || `Operational Task for ${activeIncident.id}`
    const taskStatus = activeTask?.status || (activeIncident.status === "resolved" ? "verified" : "in_progress")

    nodes.push({
      id: `tsk-${taskId}`,
      type: "Task",
      label: taskId,
      subLabel: taskTitle.slice(0, 28) + (taskTitle.length > 28 ? "…" : ""),
      x: 710,
      y: 180,
      dataRef: activeTask || { id: taskId, title: taskTitle, status: taskStatus, incident_id: activeIncident.id },
    })

    // 5. Assignee Person node
    const techId = activeTask?.assigned_to || "tech-hvac-01"
    const techName = techId === "tech-hvac-01" ? "Dave Miller" : techId

    nodes.push({
      id: `tech-${techId}`,
      type: "Person",
      label: techName,
      subLabel: "HVAC Technician",
      x: 1040,
      y: 50,
      dataRef: { id: techId, name: techName, role: "Technician" },
    })

    // 6. Outcome node
    const outResult = activeOutcome?.resolution_type || (activeIncident.status === "resolved" ? "VERIFIED_RESOLVED" : "IN_PROGRESS")
    const outSummary = activeOutcome?.summary || (activeIncident.status === "resolved" ? "Verified resolution completed" : "Work in progress")

    nodes.push({
      id: `out-${activeIncident.id}`,
      type: "Outcome",
      label: outResult,
      subLabel: outSummary,
      x: 1040,
      y: 310,
      dataRef: activeOutcome || { resolution_type: outResult, summary: outSummary },
    })
  }

  // Construct Edges with relation types between nodes
  const edges = [
    {
      from: activeIncident ? `inc-${activeIncident.id}` : "",
      to: activeIncident ? `loc-${activeIncident.id}` : "",
      label: "LOCATED_AT",
      color: "#6366f1", // indigo
    },
    {
      from: activeIncident ? `inc-${activeIncident.id}` : "",
      to: activeIncident ? `ast-${activeIncident.id}` : "",
      label: "AFFECTS_ASSET",
      color: "#f59e0b", // amber
    },
    {
      from: activeIncident ? `loc-${activeIncident.id}` : "",
      to: activeIncident ? `ast-${activeIncident.id}` : "",
      label: "HOUSES",
      color: "#8b5cf6", // purple
    },
    {
      from: activeIncident ? `inc-${activeIncident.id}` : "",
      to: nodes.find(n => n.type === "Task")?.id || "",
      label: "TRIGGERS_TASK",
      color: "#10b981", // emerald
    },
    {
      from: nodes.find(n => n.type === "Task")?.id || "",
      to: nodes.find(n => n.type === "Person")?.id || "",
      label: "ASSIGNED_TO",
      color: "#06b6d4", // cyan
    },
    {
      from: nodes.find(n => n.type === "Task")?.id || "",
      to: nodes.find(n => n.type === "Outcome")?.id || "",
      label: "PRODUCES_OUTCOME",
      color: "#22c55e", // green
    },
  ].filter(e => e.from && e.to && nodes.some(n => n.id === e.from) && nodes.some(n => n.id === e.to))

  // Viewport interactions
  const handleWheel = (e: React.WheelEvent) => {
    e.preventDefault()
    if (e.ctrlKey || e.metaKey) {
      setScale(s => Math.min(Math.max(0.3, s - e.deltaY * 0.001), 3))
    } else {
      setPosition(p => ({ x: p.x - e.deltaX, y: p.y - e.deltaY }))
    }
  }

  const handleMouseDown = (e: React.MouseEvent) => {
    if ((e.target as HTMLElement).closest('.graph-node')) return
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
  const handleReset = () => { setScale(1); setPosition({ x: 50, y: 200 }) }

  const getNodeIcon = (type: NodeType) => {
    switch(type) {
      case "Incident": return <AlertTriangle className="h-4 w-4 text-warning" />
      case "Location": return <MapPin className="h-4 w-4 text-content-muted" />
      case "Asset": return <Settings2 className="h-4 w-4 text-brand-green-dark" />
      case "Task": return <CheckCircle className="h-4 w-4 text-content-primary" />
      case "Person": return <User className="h-4 w-4 text-content-muted" />
      case "Outcome": return <CheckCircle className="h-4 w-4 text-brand-green-dark" />
      default: return <FileText className="h-4 w-4 text-content-muted" />
    }
  }

  if (!mounted) return null

  return (
    <div className="flex flex-col h-[calc(100vh-5rem)] max-w-7xl mx-auto space-y-4">
      {/* Header bar */}
      <div className="flex items-center justify-between px-4 sm:px-0">
        <div>
          <h1 className="text-h2 font-semibold text-content-primary">Operational Graph</h1>
          <p className="text-small text-content-secondary">Entity relationships live from backend operational graph</p>
        </div>
        <div className="flex items-center gap-2">
          {incidents.length > 0 && (
            <select
              value={activeIncident?.id || ""}
              onChange={(e) => handleIncidentSelect(e.target.value)}
              className="bg-surface border border-border rounded-control text-small px-3 py-1.5 font-mono max-w-xs truncate"
            >
              {incidents.map(i => (
                <option key={i.id} value={i.id}>{i.id} — {(i.signal || i.raw_signal || "").slice(0, 30)}…</option>
              ))}
            </select>
          )}
          <Button variant="outline" size="sm" onClick={fetchData} disabled={loading}>
            <RefreshCw className={`h-4 w-4 mr-2 ${loading ? "animate-spin" : ""}`} /> Refresh
          </Button>
        </div>
      </div>

      {/* Main Canvas Area */}
      <div className="flex-1 relative border border-border rounded-card bg-canvas overflow-hidden flex">
        
        {loading ? (
          <div className="absolute inset-0 flex items-center justify-center bg-canvas/80 z-20">
            <Loader2 className="h-6 w-6 animate-spin text-content-muted mr-3" />
            <span className="text-small text-content-secondary">Loading graph from backend…</span>
          </div>
        ) : error ? (
          <div className="absolute inset-0 flex flex-col items-center justify-center p-6 text-center z-20">
            <AlertTriangle className="h-8 w-8 text-red-500 mb-2" />
            <p className="font-semibold text-red-800">Backend unavailable</p>
            <p className="text-small text-red-600 mb-4">{error}</p>
            <Button variant="outline" size="sm" onClick={fetchData}>Retry</Button>
          </div>
        ) : null}

        {/* Canvas Workspace */}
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
            {/* SVG Edges & Connecting Lines */}
            <svg className="absolute inset-0 overflow-visible pointer-events-none z-0" style={{ width: 2000, height: 2000 }}>
              <defs>
                <marker id="arrow-head" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
                  <path d="M 0 0 L 10 5 L 0 10 z" fill="#64748b" />
                </marker>
                <marker id="arrow-head-active" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
                  <path d="M 0 0 L 10 5 L 0 10 z" fill="#10b981" />
                </marker>
              </defs>

              {edges.map((e, i) => {
                const from = nodes.find(n => n.id === e.from)
                const to = nodes.find(n => n.id === e.to)
                if (!from || !to) return null

                // Determine anchor connection points
                const isVerticalOffset = Math.abs(from.x - to.x) < 50
                const startX = isVerticalOffset ? from.x + NODE_WIDTH / 2 : (from.x < to.x ? from.x + NODE_WIDTH : from.x)
                const startY = isVerticalOffset ? (from.y < to.y ? from.y + NODE_HEIGHT : from.y) : from.y + NODE_HEIGHT / 2
                const endX = isVerticalOffset ? to.x + NODE_WIDTH / 2 : (from.x < to.x ? to.x : to.x + NODE_WIDTH)
                const endY = isVerticalOffset ? (from.y < to.y ? to.y : to.y + NODE_HEIGHT) : to.y + NODE_HEIGHT / 2

                const dx = Math.abs(endX - startX) / 2
                const dy = Math.abs(endY - startY) / 2
                const pathD = isVerticalOffset
                  ? `M ${startX} ${startY} C ${startX} ${startY + (from.y < to.y ? dy : -dy)}, ${endX} ${endY + (from.y < to.y ? -dy : dy)}, ${endX} ${endY}`
                  : `M ${startX} ${startY} C ${startX + (from.x < to.x ? dx : -dx)} ${startY}, ${endX + (from.x < to.x ? -dx : dx)} ${endY}, ${endX} ${endY}`

                const midX = (startX + endX) / 2
                const midY = (startY + endY) / 2
                const isSelected = selectedNode?.id === from.id || selectedNode?.id === to.id

                return (
                  <g key={i}>
                    {/* Glowing background line for selected */}
                    {isSelected && (
                      <path
                        d={pathD}
                        fill="none"
                        stroke="#10b981"
                        strokeWidth="5"
                        strokeOpacity="0.3"
                      />
                    )}
                    {/* Main connecting line */}
                    <path
                      d={pathD}
                      fill="none"
                      stroke={isSelected ? "#10b981" : (e.color || "#64748b")}
                      strokeWidth={isSelected ? "2.5" : "2"}
                      strokeDasharray={isSelected ? "none" : "none"}
                      markerEnd={isSelected ? "url(#arrow-head-active)" : "url(#arrow-head)"}
                    />
                    {/* Start & End anchor connection dots */}
                    <circle cx={startX} cy={startY} r="3.5" fill={isSelected ? "#10b981" : (e.color || "#64748b")} />
                    <circle cx={endX} cy={endY} r="3.5" fill={isSelected ? "#10b981" : (e.color || "#64748b")} />
                  </g>
                )
              })}
            </svg>

            {/* Edge Midpoint Relationship Badges */}
            {edges.map((e, i) => {
              const from = nodes.find(n => n.id === e.from)
              const to = nodes.find(n => n.id === e.to)
              if (!from || !to) return null

              const isVerticalOffset = Math.abs(from.x - to.x) < 50
              const startX = isVerticalOffset ? from.x + NODE_WIDTH / 2 : (from.x < to.x ? from.x + NODE_WIDTH : from.x)
              const startY = isVerticalOffset ? (from.y < to.y ? from.y + NODE_HEIGHT : from.y) : from.y + NODE_HEIGHT / 2
              const endX = isVerticalOffset ? to.x + NODE_WIDTH / 2 : (from.x < to.x ? to.x : to.x + NODE_WIDTH)
              const endY = isVerticalOffset ? (from.y < to.y ? to.y : to.y + NODE_HEIGHT) : to.y + NODE_HEIGHT / 2

              const midX = (startX + endX) / 2
              const midY = (startY + endY) / 2
              const isSelected = selectedNode?.id === from.id || selectedNode?.id === to.id

              return (
                <div
                  key={`badge-${i}`}
                  className={`absolute pointer-events-none -translate-x-1/2 -translate-y-1/2 text-[9px] font-mono font-bold tracking-wider px-1.5 py-0.5 rounded shadow-xs border transition-all ${
                    isSelected
                      ? "bg-brand-green text-white border-brand-green"
                      : "bg-surface text-content-secondary border-border"
                  }`}
                  style={{ left: midX, top: midY }}
                >
                  {e.label}
                </div>
              )
            })}

            {/* Nodes */}
            {nodes.map(n => (
              <div 
                key={n.id}
                className={`graph-node absolute bg-surface border rounded-card shadow-sm p-3 w-[220px] h-[80px] cursor-pointer transition-all ${
                  selectedNode?.id === n.id ? 'border-brand-green ring-2 ring-brand-green/30' : 'border-border hover:border-content-muted'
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
            
            {!loading && !error && nodes.length === 0 && (
              <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 text-content-muted text-small text-center p-8 bg-surface border rounded-lg shadow-sm">
                <AlertTriangle className="h-6 w-6 text-content-muted mx-auto mb-2" />
                No backend operational data available to map. <br/>
                Run <code className="bg-canvas px-1 rounded font-mono">opspilot demo</code> or report an incident.
              </div>
            )}
          </div>

          {/* Controls toolbar */}
          <div className="absolute top-4 left-4 flex gap-2 pointer-events-none">
            <div className="bg-surface border border-border rounded-control p-1 flex gap-1 shadow-sm pointer-events-auto">
              <Button variant="ghost" size="icon" className="h-8 w-8" onClick={handleZoomIn} title="Zoom In"><ZoomIn className="h-4 w-4" /></Button>
              <Button variant="ghost" size="icon" className="h-8 w-8" onClick={handleZoomOut} title="Zoom Out"><ZoomOut className="h-4 w-4" /></Button>
              <Button variant="ghost" size="icon" className="h-8 w-8" onClick={handleReset} title="Reset View"><RotateCcw className="h-4 w-4" /></Button>
            </div>
          </div>
        </div>

        {/* Side Panel Drawer */}
        {selectedNode && (
          <div className="w-80 bg-surface border-l border-border h-full overflow-y-auto flex flex-col z-10 shrink-0 shadow-xl">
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
                    <span>Name / ID</span>
                    <span className="font-medium font-mono text-content-primary truncate max-w-[150px]">{selectedNode.label}</span>
                  </li>
                  {selectedNode.subLabel && (
                    <li className="flex justify-between">
                      <span>Detail</span>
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

                {/* Operational Quick Answers */}
                <div className="p-3 bg-canvas border border-border rounded-lg space-y-2 mt-4 text-caption">
                  <p className="font-semibold text-content-primary uppercase text-[10px] tracking-wide">Operational Summary</p>
                  <div>
                    <span className="text-content-muted block">Why Created:</span>
                    <span className="text-content-primary font-medium">{activeIncident?.signal || activeIncident?.raw_signal || "Operational signal"}</span>
                  </div>
                  <div>
                    <span className="text-content-muted block">Affected Asset:</span>
                    <span className="text-content-primary font-medium font-mono">{activeContext?.asset?.id || activeIncident?.asset_id || "AST-HVAC-204"}</span>
                  </div>
                  <div>
                    <span className="text-content-muted block">Task Owner:</span>
                    <span className="text-content-primary font-medium">{activeTask?.assigned_to || "tech-hvac-01"}</span>
                  </div>
                  <div>
                    <span className="text-content-muted block">Resulting Outcome:</span>
                    <span className="text-content-primary font-medium">{activeOutcome?.resolution_type || (activeIncident?.status === "resolved" ? "VERIFIED" : "IN_PROGRESS")}</span>
                  </div>
                </div>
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
              </div>

            </div>
          </div>
        )}

      </div>
    </div>
  )
}
