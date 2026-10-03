"use client";
import React, { useEffect } from 'react';
import Link from 'next/link';

export default function Error({
  error,
  reset,
}: {
  error: Error & { digest?: string }
  reset: () => void
}) {
  useEffect(() => {
    console.error(error)
  }, [error])

  return (
    <div className="min-h-screen bg-[var(--color-canvas)] flex flex-col items-center justify-center px-4">
      <div className="text-center max-w-md">
        <h1 className="text-6xl font-semibold text-[var(--color-error)] mb-4">Error</h1>
        <h2 className="text-2xl font-medium text-[var(--color-content-primary)] mb-6">System Alert</h2>
        <p className="text-[var(--color-content-secondary)] mb-8">
          OpsPilot encountered an unexpected exception while processing this operational request.
        </p>
        <div className="flex flex-col sm:flex-row justify-center gap-4">
          <button onClick={() => reset()} className="inline-flex items-center justify-center px-6 py-3 border border-transparent text-sm font-medium rounded-md text-white bg-[var(--color-brand-green-dark)] hover:bg-[var(--color-brand-green)] transition-colors">
            Try Again
          </button>
          <Link href="/" className="inline-flex items-center justify-center px-6 py-3 border border-[var(--color-border)] text-sm font-medium rounded-md text-[var(--color-content-primary)] bg-[var(--color-surface)] hover:bg-[var(--color-soft-surface)] transition-colors">
            Return to Operations
          </Link>
        </div>
      </div>
    </div>
  );
}
