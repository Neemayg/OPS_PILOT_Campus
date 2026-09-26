"use client"

import { useEffect } from "react"
import { AlertTriangle, RefreshCw } from "lucide-react"
import { Button } from "@/components/ui/button"

export default function AppErrorBoundary({
  error,
  reset,
}: {
  error: Error & { digest?: string }
  reset: () => void
}) {
  useEffect(() => {
    console.error("OpsPilot App Error:", error)
  }, [error])

  return (
    <div className="min-h-[60vh] flex flex-col items-center justify-center p-6 text-center">
      <div className="w-16 h-16 bg-error-surface text-error rounded-full flex items-center justify-center mb-6">
        <AlertTriangle className="h-8 w-8" />
      </div>
      <h2 className="text-h2 font-semibold text-content-primary mb-2">Something went wrong</h2>
      <p className="text-body text-content-secondary max-w-md mb-8">
        OpsPilot encountered an unexpected error while loading this view. The operational context may be unavailable.
      </p>
      <div className="flex gap-4">
        <Button onClick={() => window.location.href = '/app'} variant="outline" className="bg-surface">
          Return to Overview
        </Button>
        <Button onClick={() => reset()} className="bg-brand-green hover:bg-brand-green-dark text-surface">
          <RefreshCw className="mr-2 h-4 w-4" />
          Try Again
        </Button>
      </div>
    </div>
  )
}
