# Evidence Handling in Offline Mode — OpsPilot Phase 9

## Overview
Field evidence (notes, checklists, photos) is the primary data captured during field operations. OpsPilot ensures evidence captured offline survives browser navigation, tab closures, and network drops.

## Storage Hierarchy

1. **Local Evidence Cache (`opspilot_cached_evidence_prefix_{taskId}`)**:
   - Stores captured evidence metadata and text notes in local storage immediately upon entry.
   - Merged into the UI evidence view alongside server-confirmed evidence.

2. **Durable Sync Queue (`opspilot_offline_queue`)**:
   - Queues `SUBMIT_EVIDENCE` operation with payload containing `evidence_type`, `notes`, `actor`, and `idempotencyKey`.

3. **Backend Upload & Verification**:
   - Upon reconnect, `drainSyncQueue()` dispatches `EvidenceApi.submit()`.
   - Axum backend validates MIME/size limits, records checksums, creates relational persistence, and emits domain event `EVIDENCE_ADDED`.
   - Local item transitions from `PENDING_SYNC` to `CONFIRMED_SERVER`.
