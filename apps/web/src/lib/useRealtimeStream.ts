"use client"
import { getApiBaseUrl } from "@/domain/api/client"
import { useEffect, useState } from "react"

export interface DomainStreamEvent {
  event_id?: string
  event_type?: string
  aggregate_type?: string
  aggregate_id?: string
  actor_id?: string
  created_at?: string
}

export function useRealtimeStream(actorId: string = "user-01") {
  const [isConnected, setIsConnected] = useState(false)
  const [lastEvent, setLastEvent] = useState<DomainStreamEvent | null>(null)

  useEffect(() => {
    const baseUrl = getApiBaseUrl()
    const streamUrl = `${baseUrl}/api/v1/stream`

    // Create EventSource with actor header passed via request params or default connection
    const eventSource = new EventSource(streamUrl)

    eventSource.onopen = () => {
      setIsConnected(true)
    }

    eventSource.onerror = () => {
      setIsConnected(false)
    }

    eventSource.addEventListener("domain_event", (e: MessageEvent) => {
      try {
        const parsed = JSON.parse(e.data)
        if (parsed.events && Array.isArray(parsed.events)) {
          parsed.events.forEach((evt: DomainStreamEvent) => {
            setLastEvent(evt)
            // Dispatch global CustomEvent so components can perform authoritative refetches
            window.dispatchEvent(new CustomEvent("opspilot:domain_event", { detail: evt }))
          })
        }
      } catch (err) {
        console.error("Failed to parse realtime domain event:", err)
      }
    })

    return () => {
      eventSource.close()
      setIsConnected(false)
    }
  }, [actorId])

  return { isConnected, lastEvent }
}
