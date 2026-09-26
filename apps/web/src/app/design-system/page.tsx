export default function DesignSystem() {
  return (
    <div className="p-8 max-w-6xl mx-auto flex flex-col gap-12 bg-canvas min-h-screen">
      <header>
        <h1 className="text-h1 font-medium text-brand-green-dark">OpsPilot Design System</h1>
        <p className="text-body text-content-secondary mt-2">Core primitives and tokens for the OpsPilot platform.</p>
      </header>

      {/* Typography */}
      <section className="space-y-6">
        <h2 className="text-h2 font-medium border-b border-border pb-2">Typography</h2>
        <div className="space-y-4">
          <div className="grid grid-cols-3 gap-4 items-center">
            <span className="text-content-muted font-mono text-small">Display</span>
            <span className="text-display col-span-2">Geist Sans 48px</span>
          </div>
          <div className="grid grid-cols-3 gap-4 items-center">
            <span className="text-content-muted font-mono text-small">H1</span>
            <span className="text-h1 col-span-2">Geist Sans 36px</span>
          </div>
          <div className="grid grid-cols-3 gap-4 items-center">
            <span className="text-content-muted font-mono text-small">H2</span>
            <span className="text-h2 col-span-2">Geist Sans 28px</span>
          </div>
          <div className="grid grid-cols-3 gap-4 items-center">
            <span className="text-content-muted font-mono text-small">H3</span>
            <span className="text-h3 col-span-2">Geist Sans 20px</span>
          </div>
          <div className="grid grid-cols-3 gap-4 items-center">
            <span className="text-content-muted font-mono text-small">Body</span>
            <span className="text-body col-span-2">Geist Sans 16px. Used for main content and descriptions.</span>
          </div>
          <div className="grid grid-cols-3 gap-4 items-center">
            <span className="text-content-muted font-mono text-small">Small</span>
            <span className="text-small col-span-2">Geist Sans 14px. Used for secondary info.</span>
          </div>
          <div className="grid grid-cols-3 gap-4 items-center">
            <span className="text-content-muted font-mono text-small">Caption</span>
            <span className="text-caption col-span-2">Geist Sans 12px. Used for tiny metadata.</span>
          </div>
          <div className="grid grid-cols-3 gap-4 items-center">
            <span className="text-content-muted font-mono text-small">Mono</span>
            <span className="font-mono text-body col-span-2">Geist Mono. INC-0042</span>
          </div>
        </div>
      </section>

      {/* Colors */}
      <section className="space-y-6">
        <h2 className="text-h2 font-medium border-b border-border pb-2">Colors</h2>
        <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
          <div className="space-y-2">
            <div className="h-16 w-full rounded-control bg-canvas border border-border"></div>
            <p className="text-small font-medium">Canvas</p>
            <p className="text-caption text-content-muted">#F7F8F6</p>
          </div>
          <div className="space-y-2">
            <div className="h-16 w-full rounded-control bg-surface border border-border"></div>
            <p className="text-small font-medium">Surface</p>
            <p className="text-caption text-content-muted">#FFFFFF</p>
          </div>
          <div className="space-y-2">
            <div className="h-16 w-full rounded-control bg-soft-surface border border-border"></div>
            <p className="text-small font-medium">Soft Surface</p>
            <p className="text-caption text-content-muted">#F0F3F0</p>
          </div>
          <div className="space-y-2">
            <div className="h-16 w-full rounded-control bg-brand-green"></div>
            <p className="text-small font-medium">Brand Green</p>
            <p className="text-caption text-content-muted">#0F5C4D</p>
          </div>
          <div className="space-y-2">
            <div className="h-16 w-full rounded-control bg-brand-green-dark"></div>
            <p className="text-small font-medium">Brand Green Dark</p>
            <p className="text-caption text-content-muted">#08463B</p>
          </div>
          <div className="space-y-2">
            <div className="h-16 w-full rounded-control bg-brand-green-soft border border-border"></div>
            <p className="text-small font-medium">Brand Green Soft</p>
            <p className="text-caption text-content-muted">#E7F2EE</p>
          </div>
          <div className="space-y-2">
            <div className="h-16 w-full rounded-control bg-warning"></div>
            <p className="text-small font-medium">Warning</p>
            <p className="text-caption text-content-muted">#A86617</p>
          </div>
          <div className="space-y-2">
            <div className="h-16 w-full rounded-control bg-warning-surface border border-warning/20"></div>
            <p className="text-small font-medium">Warning Surface</p>
            <p className="text-caption text-content-muted">#FFF4E5</p>
          </div>
          <div className="space-y-2">
            <div className="h-16 w-full rounded-control bg-error"></div>
            <p className="text-small font-medium">Error</p>
            <p className="text-caption text-content-muted">#B54436</p>
          </div>
          <div className="space-y-2">
            <div className="h-16 w-full rounded-control bg-error-surface border border-error/20"></div>
            <p className="text-small font-medium">Error Surface</p>
            <p className="text-caption text-content-muted">#FCEDEA</p>
          </div>
        </div>
      </section>

      {/* Components Example */}
      <section className="space-y-6">
        <h2 className="text-h2 font-medium border-b border-border pb-2">Components</h2>
        <div className="space-y-8">
          
          <div className="space-y-2">
            <h3 className="text-h3">Buttons</h3>
            <div className="flex gap-4 items-center">
              <button className="px-4 py-2 bg-brand-green text-surface rounded-control text-small font-medium">Primary</button>
              <button className="px-4 py-2 bg-surface text-brand-green-dark border border-border rounded-control text-small font-medium">Secondary</button>
              <button className="px-4 py-2 bg-error text-surface rounded-control text-small font-medium">Danger</button>
            </div>
          </div>
          
          <div className="space-y-2">
            <h3 className="text-h3">Badges & Statuses</h3>
            <div className="flex gap-4 items-center">
              <span className="px-2 py-1 bg-brand-green-soft text-brand-green-dark rounded text-caption font-medium">Normal</span>
              <span className="px-2 py-1 bg-warning-surface text-warning rounded text-caption font-medium">Warning</span>
              <span className="px-2 py-1 bg-error-surface text-error rounded text-caption font-medium">Error</span>
            </div>
          </div>

          <div className="space-y-2">
            <h3 className="text-h3">Cards</h3>
            <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
              <div className="bg-surface border border-border rounded-card p-6 shadow-sm">
                <h4 className="text-h3 font-medium mb-2">Room 204 AC Leak</h4>
                <p className="text-small text-content-secondary mb-4">Reported by student 10 mins ago. High priority due to electrical proximity.</p>
                <div className="flex justify-between items-center">
                  <span className="px-2 py-1 bg-error-surface text-error rounded text-caption font-medium">High Priority</span>
                  <button className="px-3 py-1.5 bg-brand-green text-surface rounded-control text-small font-medium">Review</button>
                </div>
              </div>
            </div>
          </div>

        </div>
      </section>
    </div>
  );
}
