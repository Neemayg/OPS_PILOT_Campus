import React from 'react';

export default function Loading() {
  return (
    <div className="min-h-screen bg-[var(--color-canvas)] flex flex-col items-center justify-center px-4">
      <div className="flex flex-col items-center gap-4">
        <div className="flex items-center gap-2 text-[var(--color-brand-green-dark)]">
          <span className="relative flex h-3 w-3">
            <span className="animate-ping absolute inline-flex h-full w-full rounded-full bg-[var(--color-brand-green)] opacity-75"></span>
            <span className="relative inline-flex rounded-full h-3 w-3 bg-[var(--color-brand-green)]"></span>
          </span>
          <span className="text-sm font-mono tracking-widest uppercase text-[var(--color-content-secondary)]">Initializing</span>
        </div>
      </div>
    </div>
  );
}
