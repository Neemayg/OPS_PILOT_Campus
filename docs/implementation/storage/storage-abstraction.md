# Persistent Evidence Storage & Cryptographic Hashing

## Overview

In Phase 28, OpsPilot introduced an isolated storage abstraction layer (`EvidenceStorage`) to handle file persistence for field execution evidence (photos, thermal imaging, digital multimeter measurements).

## Architecture

```
[ HTTP Upload Request ]
          ↓
[ EvidenceStorage Trait ]
          ↓
    +-----+-----+
    |           |
[ LocalStorage ] [ S3Storage (Future) ]
    |
    ↓
[ File System Path: ./uploads/{incident_id}/{file_id}.jpg ]
    ↓
[ SHA-256 Hash Computation ]
    ↓
[ Database Persistence: verification_evidence ]
```

## Implementation Details

- **Trait Interface**: `EvidenceStorage` defines `save_evidence(task_id, file_name, bytes) -> Result<StorageResult>`.
- **Local Implementation**: `LocalEvidenceStorage` saves files to disk while computing SHA-256 hashes in a single pass.
- **SHA-256 Hash**: Every uploaded artifact receives a SHA-256 checksum stored in SQLite `verification_evidence.sha256_hash` to ensure data tamper-evidence.
- **Zero-Byte Guard**: Upload requests containing 0-byte buffer payloads are rejected with HTTP 400 Bad Request.
