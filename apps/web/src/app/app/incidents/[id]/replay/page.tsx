"use client"

import { useEffect, useState } from "react"
import { useParams, useRouter } from "next/navigation"
import Link from "next/link"
import { ChevronRight, Play, Pause, SkipBack, SkipForward, Rewind, FastForward, Activity, User, FileText, CheckCircle, Clock } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent } from "@/components/ui/card"
import { useOpsStore } from "@/domain/store"

export default function IncidentReplayPage() {
  const router = useRouter()
  const params = useParams()
  const id = params.id as string
  
  const incident = useOpsStore(state => state.incidents[id])
  const events = incident?.events || []
  
  const [currentIndex, setCurrentIndex] = useState(0)
  const [isPlaying, setIsPlaying] = useState(false)
  const [playbackSpeed, setPlaybackSpeed] = useState(1000)

  // Redirect if not found
  useEffect(() => {
    if (!incident) {
      router.push("/app")
    }
  }, [incident, router])

  // Playback loop
  useEffect(() => {
    let interval: NodeJS.Timeout
    if (isPlaying && currentIndex < events.length - 1) {
      interval = setInterval(() => {
        setCurrentIndex(prev => {
          if (prev >= events.length - 1) {
            setIsPlaying(false)
            return prev
          }
          return prev + 1
        })
      }, playbackSpeed)
    } else if (currentIndex >= events.length - 1) {
      setIsPlaying(false)
    }
    return () => clearInterval(interval)
  }, [isPlaying, currentIndex, events.length, playbackSpeed])

  if (!incident) return null

  const handlePlayPause = () => setIsPlaying(!isPlaying)
  const handleNext = () => setCurrentIndex(Math.min(currentIndex + 1, events.length - 1))
  const handlePrev = () => setCurrentIndex(Math.max(currentIndex - 1, 0))
  const handleReset = () => { setIsPlaying(false); setCurrentIndex(0); }

  const currentEvent = events[currentIndex]
  
  // Format the time since incident start
  const startTime = new Date(events[0]?.timestamp || incident.createdAt).getTime()
  const currentTime = currentEvent ? new Date(currentEvent.timestamp).getTime() : startTime
  const diffMs = currentTime - startTime
  const diffMins = Math.floor(diffMs / 60000)
  
  const progressPercent = events.length > 1 ? (currentIndex / (events.length - 1)) * 100 : 0

  return (
    <div className="max-w-7xl mx-auto space-y-6 pb-24 h-[calc(100vh-64px)] flex flex-col">
      
      {/* Header */}
      <div className="shrink-0">
        <nav className="flex items-center text-small text-content-secondary gap-2 mb-4">
          <Link href="/app/incidents" className="hover:text-content-primary transition-colors">Incidents</Link>
          <ChevronRight className="h-4 w-4" />
          <Link href={`/app/incidents/${id}`} className="hover:text-content-primary transition-colors">{id}</Link>
          <ChevronRight className="h-4 w-4" />
          <span className="text-content-primary font-medium">Operational Replay</span>
        </nav>
        
        <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
          <div>
            <h1 className="text-h1 font-semibold text-content-primary flex items-center gap-3">
              <Activity className="h-6 w-6 text-brand-green-dark" />
              Event Replay
            </h1>
          </div>
          <div className="flex items-center gap-4">
            <div className="text-small font-mono bg-surface border border-border rounded-control px-3 py-1 flex items-center gap-2">
               <Clock className="h-4 w-4 text-content-muted" />
               T+ {diffMins} min
            </div>
          </div>
        </div>
      </div>

      <div className="grid md:grid-cols-3 gap-6 flex-1 min-h-0">
        
        {/* Left Column: Timeline List */}
        <div className="md:col-span-1 bg-surface border border-border rounded-card overflow-hidden flex flex-col">
           <div className="p-4 border-b border-border bg-canvas/50">
             <h3 className="font-semibold text-content-primary">Event History</h3>
             <p className="text-caption text-content-secondary">{events.length} events recorded</p>
           </div>
           <div className="flex-1 overflow-y-auto p-4 space-y-4">
              {events.map((evt, idx) => (
                 <button 
                   key={evt.id}
                   onClick={() => { setIsPlaying(false); setCurrentIndex(idx); }}
                   className={`w-full text-left p-3 rounded-control border transition-colors ${
                     idx === currentIndex 
                       ? "bg-brand-green-soft border-brand-green ring-1 ring-brand-green" 
                       : idx < currentIndex
                         ? "bg-canvas border-border opacity-70"
                         : "bg-surface border-border hover:border-brand-green/40"
                   }`}
                 >
                   <div className="flex justify-between items-center mb-1">
                     <span className={`text-caption font-mono ${idx === currentIndex ? "text-brand-green-dark" : "text-content-muted"}`}>
                       {new Date(evt.timestamp).toLocaleTimeString([], {hour: '2-digit', minute:'2-digit', second:'2-digit'})}
                     </span>
                     {idx === currentIndex && <Badge variant="secondary" className="bg-brand-green text-surface hover:bg-brand-green">Active</Badge>}
                   </div>
                   <div className={`font-semibold text-small ${idx === currentIndex ? "text-content-primary" : "text-content-secondary"}`}>
                     {evt.type.replace(/_/g, " ")}
                   </div>
                 </button>
              ))}
           </div>
        </div>

        {/* Right Column: Event Detail */}
        <div className="md:col-span-2 bg-surface border border-border rounded-card overflow-hidden flex flex-col">
           <div className="p-6 border-b border-border bg-canvas/50 flex justify-between items-center shrink-0">
             <h3 className="font-semibold text-content-primary">Operational Context</h3>
             <Badge variant="outline" className="border-border">Event {currentIndex + 1} of {events.length}</Badge>
           </div>
           
           <div className="flex-1 overflow-y-auto p-6 flex items-center justify-center">
             {currentEvent ? (
               <div className="w-full max-w-lg space-y-6 animate-in fade-in slide-in-from-bottom-2 duration-300">
                 <div className="text-center space-y-2 mb-8">
                   <div className="inline-flex h-12 w-12 rounded-full bg-brand-green-soft items-center justify-center text-brand-green-dark mb-2">
                     <Activity className="h-6 w-6" />
                   </div>
                   <h2 className="text-h2 font-semibold text-content-primary tracking-tight">
                     {currentEvent.type.replace(/_/g, " ")}
                   </h2>
                   <p className="text-body text-content-secondary">{currentEvent.description}</p>
                 </div>
                 
                 <Card className="shadow-none border-border">
                   <CardContent className="p-0">
                     <ul className="divide-y divide-border text-small">
                       <li className="flex justify-between p-4">
                         <span className="text-content-secondary flex items-center gap-2"><Clock className="h-4 w-4"/> Timestamp</span>
                         <span className="font-medium font-mono">{new Date(currentEvent.timestamp).toLocaleString()}</span>
                       </li>
                       <li className="flex justify-between p-4 bg-canvas/30">
                         <span className="text-content-secondary flex items-center gap-2"><User className="h-4 w-4"/> Actor</span>
                         <span className="font-medium text-right">
                           {currentEvent.actor.name} <br/>
                           <span className="text-caption text-content-muted font-normal">{currentEvent.actor.role}</span>
                         </span>
                       </li>
                       <li className="flex justify-between p-4">
                         <span className="text-content-secondary flex items-center gap-2"><FileText className="h-4 w-4"/> System Record</span>
                         <span className="font-medium font-mono text-content-muted">{currentEvent.id}</span>
                       </li>
                     </ul>
                   </CardContent>
                 </Card>
               </div>
             ) : (
               <div className="text-content-muted text-small flex flex-col items-center">
                 <CheckCircle className="h-8 w-8 mb-2 opacity-20" />
                 No event selected
               </div>
             )}
           </div>
        </div>
      </div>

      {/* Playback Controls (Sticky Footer) */}
      <div className="shrink-0 bg-canvas/80 backdrop-blur-md border border-border rounded-card p-4 flex flex-col sm:flex-row justify-between items-center gap-4 mt-auto">
        
        <div className="flex items-center gap-3 w-full sm:w-1/3">
          <Button variant="outline" size="icon" onClick={handleReset} disabled={currentIndex === 0 && !isPlaying} title="Reset">
            <Rewind className="h-4 w-4" />
          </Button>
          <Button variant="outline" size="icon" onClick={handlePrev} disabled={currentIndex === 0}>
            <SkipBack className="h-4 w-4" />
          </Button>
          <Button 
            className="w-16 h-12 rounded-xl"
            onClick={handlePlayPause}
            disabled={currentIndex >= events.length - 1 && !isPlaying}
          >
            {isPlaying ? <Pause className="h-5 w-5" /> : <Play className="h-5 w-5 ml-1" />}
          </Button>
          <Button variant="outline" size="icon" onClick={handleNext} disabled={currentIndex >= events.length - 1}>
            <SkipForward className="h-4 w-4" />
          </Button>
        </div>

        <div className="w-full sm:w-1/3 px-4 flex items-center gap-4">
           <span className="text-caption font-mono text-content-muted w-12">{new Date(events[0]?.timestamp || 0).toLocaleTimeString([], {hour: '2-digit', minute:'2-digit'})}</span>
           <div className="flex-1 h-2 bg-border rounded-full overflow-hidden relative">
             <div 
               className="absolute top-0 bottom-0 left-0 bg-brand-green transition-all duration-300 ease-linear" 
               style={{ width: `${progressPercent}%` }} 
             />
           </div>
           <span className="text-caption font-mono text-content-muted w-12 text-right">{new Date(events[events.length-1]?.timestamp || 0).toLocaleTimeString([], {hour: '2-digit', minute:'2-digit'})}</span>
        </div>

        <div className="flex items-center justify-end w-full sm:w-1/3">
          <Button variant="ghost" className="text-content-secondary text-small bg-surface" onClick={() => setPlaybackSpeed(s => s === 1000 ? 500 : s === 500 ? 250 : 1000)}>
             Speed: {playbackSpeed === 1000 ? '1x' : playbackSpeed === 500 ? '2x' : '4x'}
          </Button>
        </div>

      </div>

    </div>
  )
}
