"use client"

import { useEffect, useState } from "react"
import { useParams, useRouter } from "next/navigation"
import Link from "next/link"
import {
  ChevronRight, Play, Pause, SkipBack, SkipForward,
  Rewind, FastForward, Activity, User, FileText,
  CheckCircle, Clock, AlertTriangle, Loader2,
} from "lucide-react"

import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent } from "@/components/ui/card"
import { ReplayApi, BackendReplayEvent, isApiError } from "@/domain/api/client"

// Map event type to icon
function eventIcon(type: string) {
  if (type.includes("CREATED") || type.includes("SIGNAL")) return <Activity className="h-4 w-4" />
  if (type.includes("VERIFIED") || type.includes("RESOLVED") || type.includes("OUTCOME")) return <CheckCircle className="h-4 w-4 text-green-600" />
  if (type.includes("TASK") || type.includes("EVIDENCE")) return <FileText className="h-4 w-4" />
  if (type.includes("APPROVED") || type.includes("ASSIGNED")) return <User className="h-4 w-4" />
  return <Clock className="h-4 w-4" />
}

// Format duration in seconds to human-readable
function formatDuration(seconds?: number): string {
  if (!seconds) return "N/A"
  if (seconds < 60) return `${seconds}s`
  const mins = Math.floor(seconds / 60)
  if (mins < 60) return `${mins}m ${seconds % 60}s`
  return `${Math.floor(mins / 60)}h ${mins % 60}m`
}

export default function IncidentReplayPage() {
  const router = useRouter()
  const params = useParams()
  const id = params.id as string

  const [replay, setReplay] = useState<{ events: BackendReplayEvent[]; total_events: number; duration_seconds?: number } | null>(null)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [currentIndex, setCurrentIndex] = useState(0)
  const [isPlaying, setIsPlaying] = useState(false)
  const [playbackSpeed, setPlaybackSpeed] = useState(1000)

  useEffect(() => {
    const fetchReplay = async () => {
      setLoading(true)
      setError(null)
      try {
        const data = await ReplayApi.get(id)
        setReplay(data)
      } catch (e) {
        if (isApiError(e) && e.status === 404) {
          router.push("/app/incidents")
        } else {
          setError(isApiError(e) ? e.message : "Could not load replay from backend.")
        }
      } finally {
        setLoading(false)
      }
    }
    fetchReplay()
  }, [id, router])

  // Playback loop
  useEffect(() => {
    let interval: NodeJS.Timeout
    if (replay && isPlaying && currentIndex < replay.events.length - 1) {
      interval = setInterval(() => {
        setCurrentIndex(prev => {
          if (prev >= replay.events.length - 1) {
            setIsPlaying(false)
            return prev
          }
          return prev + 1
        })
      }, playbackSpeed)
    } else if (replay && currentIndex >= replay.events.length - 1) {
      setIsPlaying(false)
    }
    return () => clearInterval(interval)
  }, [isPlaying, currentIndex, replay, playbackSpeed])

  if (loading) {
    return (
      <div className="max-w-7xl mx-auto flex items-center justify-center h-64">
        <Loader2 className="h-6 w-6 animate-spin text-content-muted mr-3" />
        <span className="text-content-secondary">Loading replay from backend…</span>
      </div>
    )
  }

  if (error) {
    return (
      <div className="max-w-7xl mx-auto">
        <Card className="p-6 border-red-200 bg-red-50">
          <div className="flex items-start gap-3">
            <AlertTriangle className="h-5 w-5 text-red-500 shrink-0" />
            <div>
              <p className="font-medium text-red-800">Replay unavailable</p>
              <p className="text-small text-red-600 mt-1">{error}</p>
            </div>
          </div>
        </Card>
      </div>
    )
  }

  if (!replay || replay.events.length === 0) {
    return (
      <div className="max-w-7xl mx-auto">
        <Card className="p-8 border-border text-center">
          <p className="text-content-secondary">No audit events found for this incident.</p>
        </Card>
      </div>
    )
  }

  const events = replay.events
  const currentEvent = events[currentIndex]
  const startTime = new Date(events[0].occurred_at).getTime()
  const currentTime = new Date(currentEvent.occurred_at).getTime()
  const diffMins = Math.floor((currentTime - startTime) / 60000)
  const progressPercent = events.length > 1 ? (currentIndex / (events.length - 1)) * 100 : 0

  return (
    <div className="max-w-7xl mx-auto space-y-6 pb-24 flex flex-col" style={{ minHeight: "calc(100vh - 64px)" }}>

      {/* Header */}
      <div className="shrink-0">
        <nav className="flex items-center text-small text-content-secondary gap-2 mb-4">
          <Link href="/app/incidents" className="hover:text-content-primary transition-colors">Incidents</Link>
          <ChevronRight className="h-4 w-4" />
          <Link href={`/app/incidents/${id}`} className="hover:text-content-primary transition-colors">{id}</Link>
          <ChevronRight className="h-4 w-4" />
          <span className="text-content-primary font-medium">Operational Replay</span>
        </nav>

        <div className="flex flex-col sm:flex-row sm:items-start justify-between gap-4">
          <div>
            <h1 className="text-h1 font-semibold">Operational Replay</h1>
            <p className="text-body text-content-secondary mt-1">
              {events.length} audit events · Duration: {formatDuration(replay.duration_seconds)}
            </p>
          </div>
          <Badge className="bg-brand-green-soft text-brand-green-dark self-start">
            BACKEND AUDIT LOG
          </Badge>
        </div>
      </div>

      {/* Playback Controls */}
      <Card className="p-4 shrink-0">
        <div className="space-y-3">
          {/* Progress bar */}
          <div className="relative h-2 bg-surface rounded-full overflow-hidden">
            <div
              className="absolute left-0 top-0 h-full bg-brand-green transition-all duration-300"
              style={{ width: `${progressPercent}%` }}
            />
          </div>

          <div className="flex items-center justify-between text-caption text-content-muted">
            <span>Event {currentIndex + 1} of {events.length}</span>
            <span>+{diffMins}m from start</span>
          </div>

          <div className="flex items-center justify-center gap-3">
            <Button variant="outline" size="icon" onClick={() => { setIsPlaying(false); setCurrentIndex(0) }}>
              <Rewind className="h-4 w-4" />
            </Button>
            <Button variant="outline" size="icon" onClick={() => setCurrentIndex(Math.max(currentIndex - 1, 0))}>
              <SkipBack className="h-4 w-4" />
            </Button>
            <Button size="icon" onClick={() => setIsPlaying(!isPlaying)} className="h-10 w-10">
              {isPlaying ? <Pause className="h-5 w-5" /> : <Play className="h-5 w-5" />}
            </Button>
            <Button variant="outline" size="icon" onClick={() => setCurrentIndex(Math.min(currentIndex + 1, events.length - 1))}>
              <SkipForward className="h-4 w-4" />
            </Button>
            <Button variant="outline" size="icon" onClick={() => setCurrentIndex(events.length - 1)}>
              <FastForward className="h-4 w-4" />
            </Button>
            <select
              className="ml-2 text-caption bg-surface border border-border rounded px-2 py-1"
              value={playbackSpeed}
              onChange={e => setPlaybackSpeed(Number(e.target.value))}
            >
              <option value={2000}>0.5×</option>
              <option value={1000}>1×</option>
              <option value={500}>2×</option>
              <option value={250}>4×</option>
            </select>
          </div>
        </div>
      </Card>

      {/* Current Event */}
      {currentEvent && (
        <Card className="p-6 border-brand-green/30 bg-surface shrink-0">
          <div className="flex items-start gap-4">
            <div className="bg-brand-green-soft p-2 rounded-lg text-brand-green-dark shrink-0">
              {eventIcon(currentEvent.event_type)}
            </div>
            <div className="flex-1 min-w-0">
              <div className="flex flex-wrap items-center gap-2 mb-2">
                <span className="font-mono text-small font-semibold">{currentEvent.event_type}</span>
                <Badge className="text-xs bg-surface border-border text-content-secondary">
                  {currentEvent.actor} · {currentEvent.actor_authority}
                </Badge>
              </div>
              <p className="text-small text-content-secondary">
                {new Date(currentEvent.occurred_at).toLocaleString()}
              </p>
              {currentEvent.metadata && Object.keys(currentEvent.metadata).length > 0 && (
                <div className="mt-3 bg-canvas rounded p-3 font-mono text-caption text-content-muted overflow-auto max-h-32">
                  {JSON.stringify(currentEvent.metadata, null, 2)}
                </div>
              )}
            </div>
          </div>
        </Card>
      )}

      {/* All Events Timeline */}
      <div className="flex-1 overflow-auto">
        <h3 className="text-small font-semibold mb-3 text-content-secondary">Full Timeline</h3>
        <div className="space-y-2">
          {events.map((evt, idx) => (
            <button
              key={evt.id}
              onClick={() => { setIsPlaying(false); setCurrentIndex(idx) }}
              className={`w-full text-left p-3 rounded-lg border transition-colors ${
                idx === currentIndex
                  ? "border-brand-green bg-brand-green-soft/20"
                  : idx < currentIndex
                    ? "border-border bg-surface opacity-60"
                    : "border-border bg-canvas"
              }`}
            >
              <div className="flex items-center gap-3">
                <span className="font-mono text-caption text-content-muted w-6 text-right shrink-0">
                  {idx + 1}
                </span>
                <span className="text-small font-medium flex-1">{evt.event_type}</span>
                <span className="text-caption text-content-muted">
                  {evt.actor}
                </span>
                <span className="font-mono text-caption text-content-muted whitespace-nowrap">
                  {new Date(evt.occurred_at).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", second: "2-digit" })}
                </span>
              </div>
            </button>
          ))}
        </div>
      </div>
    </div>
  )
}
