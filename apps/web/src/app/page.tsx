import Link from "next/link";

export default function Home() {
  return (
    <main className="flex-1 flex flex-col items-center justify-center p-8 text-center min-h-screen">
      <h1 className="text-display font-medium text-brand-green-dark mb-4">
        OpsPilot
      </h1>
      <p className="text-h2 font-medium mb-2">
        Operational Intelligence & Execution Layer for the Physical World.
      </p>
      <p className="text-body text-content-secondary mb-12">
        From fragmented signals to verified outcomes.
      </p>
      
      <div className="flex gap-4">
        <Link 
          href="/app"
          className="px-6 py-3 bg-brand-green text-surface rounded-control font-medium hover:bg-brand-green-dark transition-colors"
        >
          Enter Demo
        </Link>
        <Link 
          href="/design-system"
          className="px-6 py-3 bg-soft-surface text-brand-green-dark border border-border rounded-control font-medium hover:bg-canvas transition-colors"
        >
          See Design System
        </Link>
      </div>
    </main>
  );
}
