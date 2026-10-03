import React from 'react';

export default function TermsOfService() {
  return (
    <div className="min-h-screen bg-[var(--color-canvas)] pt-32 pb-16 px-4">
      <div className="max-w-3xl mx-auto">
        <h1 className="text-3xl font-semibold mb-8 text-[var(--color-content-primary)]">Terms of Service</h1>
        <div className="bg-[var(--color-surface)] border border-[var(--color-border)] rounded-xl p-8">
          <p className="text-xl font-medium text-[var(--color-error)] border-l-4 border-[var(--color-error)] pl-4">LEGAL CONTENT REQUIRED</p>
        </div>
      </div>
    </div>
  );
}
