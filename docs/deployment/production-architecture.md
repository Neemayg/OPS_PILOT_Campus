# OpsPilot Production Architecture & Topology

## System Architecture

```
[ Browser / Mobile PWA ]
          ↓ HTTPS
[ Next.js Reverse Proxy / Web Frontend ] (Port 3000)
          ↓ REST / JSON
[ Rust Axum Control Plane ] (Port 8000)
    │        │         │          │
    │        │         │          +----> [ S3 Object Storage / Local Disk ]
    │        │         +---------------> [ In-Process SQLite DB (WAL Mode) ]
    │        +-------------------------> [ Background Job & SLA Engine ]
    +----------------------------------> [ Institutional OIDC / SSO ]
```

## Production Components

1. **Control Plane**: Single Rust binary compiled with release optimizations for high throughput and deterministic memory efficiency.
2. **Database**: SQLite embedded database running with Write-Ahead Logging (`WAL` mode) and synchronous=NORMAL for concurrent multi-reader/single-writer safety.
3. **Frontend**: Next.js 16 (React 19) PWA with service workers for offline technician synchronization.
4. **Storage Abstraction**: `EvidenceStorage` trait with SHA-256 cryptographic checksum computation. Fallback to local filesystem or S3 object storage bucket.
5. **Security**: Server-side Axum middleware validating bearer tokens, active user statuses, and enforcing role hierarchy.
