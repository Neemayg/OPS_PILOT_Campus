"use client"
import { useEffect, useRef } from "react"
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

  return (
    <header className="h-16 flex items-center justify-between border-b border-border bg-canvas px-4 sm:px-6 lg:px-8">
      <div className="flex items-center">
        <div className="text-small font-medium text-content-primary flex items-center gap-2 cursor-pointer">
          Demo University
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="m6 9 6 6 6-6"/></svg>
        </div>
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
