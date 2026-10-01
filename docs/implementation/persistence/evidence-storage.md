# OpsPilot Evidence & Binary Storage Architecture

## 1. Storage Separation Principle

OpsPilot strictly separates **structured evidence metadata** from **binary content**:

```text
Upload Evidence Request
         │
         ▼
Axum Backend Handler (`upload_evidence`)
         │
         ├────────────────────────────────────────┐
         ▼                                        ▼
Compute SHA-256 Checksum & File Metadata   Write Binary Content to Storage Backend
         │                                 (LocalStorage / S3 Object Storage)
         ▼                                        │
Persist Metadata in PostgreSQL                    │
(`storage_reference`, `checksum`, `file_size`)    │
         │                                        │
         └───────────────────┬────────────────────┘
                             │
                             ▼
              Return Verified Evidence Response
```

---

## 2. Storage Drivers

1. **LocalStorage** (`services/api/src/storage/local.rs`):
   - Used for local development and isolated testing.
   - Stores files in configured local directory (`./storage/`).
2. **S3 / Object Storage**:
   - Production target using AWS S3, Cloudflare R2, or MinIO.
   - Credentials managed via standard environment variables (`S3_BUCKET`, `S3_REGION`, `S3_ENDPOINT`).
   - Browser client receives binary stream via authorized Rust API proxy; direct bucket credentials are never exposed to the frontend.
