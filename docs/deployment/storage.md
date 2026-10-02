# Evidence Storage Production Boundary

## Overview

Field execution evidence (SOP completion photos, thermal camera scans, multimeter readings) is uploaded by Technicians and verified by Supervisors.

## Storage Abstraction Modes

1. **Local Storage (`LOCAL`)**:
   - Files stored on filesystem at `./uploads/{incident_id}/{file_id}.ext`.
   - SHA-256 hash generated during stream writing.
   - Recommended for development and single-server pilot deployments.

2. **S3 Storage (`S3`)**:
   - Triggered when `S3_BUCKET` is configured in environment variables.
   - Saves objects with immutable references.
   - Computes SHA-256 hash before uploading.

## Cryptographic Validation
All uploads require non-zero payload buffers. 0-byte or corrupted files are rejected with `400 Bad Request`.
