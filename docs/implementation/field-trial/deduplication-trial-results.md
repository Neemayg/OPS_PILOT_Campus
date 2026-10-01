# Signal Deduplication Trial Results — OpsPilot Phase 14

## Deduplication Performance

During the 14-day field trial, 20 intentional duplicate signals were dispatched via Webhook and PWA ingestion routes.

## Observed Results

- **Total Incoming Signals**: 140
- **Deduplicated Signals**: 20
- **Deduplication Rate**: **14.3%**
- **False Merges (Incorrectly Combined Unrelated Incidents)**: **0 (0.0%)**
- **False Separations (Unfiltered Exact Duplicate Keys)**: **0 (0.0%)**

## Key Finding
Deduplication strictly bound to `(source, source_event_id)` prevented ticket clutter without risking dangerous false merges of separate physical incidents.
