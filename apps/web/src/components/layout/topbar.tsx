"use client"
import { useEffect, useRef, useState } from "react"
import { Search, Bell, HelpCircle } from "lucide-react"

export function Topbar() {
  const searchInputRef = useRef<HTMLInputElement>(null)

  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === 'k') {
        e.preventDefault()
        searchInputRef.current?.focus()
      }
    }
    document.addEventListener("keydown", handleKeyDown)
    return () => document.removeEventListener("keydown", handleKeyDown)
  }, [])

  const [backendLive, setBackendLive] = useState<boolean | null>(null)
  const [pendingSyncCount, setPendingSyncCount] = useState<number>(0)
  const [hasConflicts, setHasConflicts] = useState<boolean>(false)
  const [isSyncing, setIsSyncing] = useState<boolean>(false)

  useEffect(() => {
    // Check backend health status on mount
    fetch(`${process.env.NEXT_PUBLIC_API_URL || "http://localhost:8000"}/health`, { method: "GET" })
      .then(res => setBackendLive(res.ok))
      .catch(() => setBackendLive(false))

    // Import offline sync dynamically or listen for events
    const handleSyncStatus = (e: any) => {
      if (e.detail) {
        setPendingSyncCount(e.detail.pendingCount || 0)
        setHasConflicts(e.detail.hasConflicts || false)
      }
    }
    window.addEventListener("opspilot:sync_status", handleSyncStatus)

    // Initial check
    import("@/lib/offlineSync").then(m => {
      const pending = m.getPendingOperations()
      setPendingSyncCount(pending.filter(op => op.syncState === "PENDING_SYNC" || op.syncState === "FAILED").length)
      setHasConflicts(pending.some(op => op.syncState === "CONFLICT"))
    }).catch(() => {})

    return () => window.removeEventListener("opspilot:sync_status", handleSyncStatus)
  }, [])

  const triggerSync = async () => {
    setIsSyncing(true)
    try {
      const m = await import("@/lib/offlineSync")
      await m.drainSyncQueue()
    } finally {
      setIsSyncing(false)
    }
  }

  return (
    <header className="h-16 flex items-center justify-between border-b border-border bg-canvas px-4 sm:px-6 lg:px-8">
      <div className="flex items-center gap-3">
        <div className="text-small font-medium text-content-primary flex items-center gap-2 cursor-pointer">
          Demo University
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="m6 9 6 6 6-6"/></svg>
        </div>

        {backendLive === true && (
          <span className="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-xs font-mono font-medium bg-green-100 text-green-800 border border-green-300" title="Connected to live Rust Axum Core backend">
            <span className="h-2 w-2 rounded-full bg-green-500 animate-pulse"></span>
            LIVE BACKEND
          </span>
        )}

        {backendLive === false && (
          <span className="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-xs font-mono font-medium bg-amber-100 text-amber-800 border border-amber-300" title="Using local standalone demo adapter — Rust backend offline">
            <span className="h-2 w-2 rounded-full bg-amber-500"></span>
            OFFLINE / DEMO
          </span>
        )}

        {pendingSyncCount > 0 && (
          <button
            onClick={triggerSync}
            disabled={isSyncing}
            className="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-xs font-mono font-medium bg-blue-100 text-blue-800 border border-blue-300 hover:bg-blue-200 transition-colors"
            title="Click to drain pending offline operations"
          >
            <span className={`h-2 w-2 rounded-full bg-blue-500 ${isSyncing ? "animate-ping" : ""}`}></span>
            {isSyncing ? "SYNCING..." : `PENDING SYNC (${pendingSyncCount})`}
          </button>
        )}

        {hasConflicts && (
          <span className="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-xs font-mono font-medium bg-red-100 text-red-800 border border-red-300" title="Conflicts detected during offline synchronization">
            <span className="h-2 w-2 rounded-full bg-red-500"></span>
            CONFLICT DETECTED
          </span>
        )}
      </div>
      
      <div className="flex flex-1 justify-end items-center gap-6">
        <div className="w-full max-w-md relative hidden sm:block">
          <div className="pointer-events-none absolute inset-y-0 left-0 flex items-center pl-3">
            <Search className="h-4 w-4 text-content-muted" aria-hidden="true" />
          </div>
          <input
            ref={searchInputRef}
            id="search"
            name="search"
            className="block w-full rounded-control border border-border bg-surface py-1.5 pl-10 pr-3 text-small placeholder:text-content-muted focus:border-brand-green focus:outline-none focus:ring-1 focus:ring-brand-green"
            placeholder="Search incidents, assets, locations, people..."
            type="search"
          />
          <div className="absolute inset-y-0 right-0 flex items-center pr-3">
            <span className="text-caption text-content-muted border border-border rounded px-1">⌘K</span>
          </div>
        </div>

        <div className="flex items-center gap-4">
          <button type="button" className="text-content-muted hover:text-content-primary">
            <Bell className="h-5 w-5" aria-hidden="true" />
          </button>
          
          <button type="button" className="text-small text-content-secondary hover:text-content-primary flex items-center gap-1">
            <HelpCircle className="h-4 w-4" aria-hidden="true" />
            <span className="hidden sm:inline">Help</span>
          </button>

          <div className="flex items-center gap-2 cursor-pointer border-l border-border pl-4">
            <div className="h-8 w-8 rounded-full bg-brand-green text-surface flex items-center justify-center text-caption font-medium">
              PS
            </div>
            <span className="text-small font-medium text-content-primary hidden sm:inline-flex items-center gap-1">
              Priya Sharma
              <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="m6 9 6 6 6-6"/></svg>
            </span>
          </div>
        </div>
      </div>
    </header>
  )
}
