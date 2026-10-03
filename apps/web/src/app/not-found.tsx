"use client";
import React from 'react';
import Link from 'next/link';

export default function NotFound() {
  return (
    <div className="min-h-screen bg-[var(--color-canvas)] flex flex-col items-center justify-center px-4">
      <div className="text-center max-w-md">
        <h1 className="text-6xl font-semibold text-[var(--color-brand-green-dark)] mb-4">404</h1>
        <h2 className="text-2xl font-medium text-[var(--color-content-primary)] mb-6">Page Not Found</h2>
        <p className="text-[var(--color-content-secondary)] mb-8">
          The requested operational surface could not be located.
        </p>
        <Link href="/" className="inline-flex items-center justify-center px-6 py-3 border border-transparent text-sm font-medium rounded-md text-white bg-[var(--color-brand-green-dark)] hover:bg-[var(--color-brand-green)] transition-colors">
          Return to Operations
        </Link>
      </div>
    </div>
  );
}
