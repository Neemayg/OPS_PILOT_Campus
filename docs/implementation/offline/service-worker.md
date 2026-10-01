# Service Worker Strategy & Role — OpsPilot Phase 9

## Role of Service Worker
In OpsPilot, the Service Worker is strictly responsible for:
- Application Shell caching (HTML, JS bundles, CSS, icons).
- Offline PWA launch and asset delivery.

## Anti-Pattern Avoidance
- **No Hidden Database**: The service worker does NOT act as a shadow operational database or attempt background business logic mutation.
- **Explicit Application Control**: Business data caching and queue draining are handled explicitly by `apps/web/src/lib/offlineSync.ts` in application space. This ensures full transparency, predictable debugging, and React UI reactivity.

## Service Worker Manifest & Configuration
- Defined via Next.js PWA manifest (`apps/web/src/app/manifest.ts`).
- Service worker caches core UI assets while delegating API data sync to the OpsPilot Sync Engine.
