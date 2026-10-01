# Voice & Speech Signal Intake Architecture — OpsPilot Phase 13

## Voice Ingestion Pipeline

```
[ Operator Voice Input ] ──> [ Browser Web Speech API ] ──> [ Transcript Normalization ] ──> [ Canonical Signal API ]
```

## Current vs Future Boundary
- **Current Implementation**: Browser-based Web Speech API captures voice audio, generates transcript text, and submits to `POST /api/v1/incidents` or `/api/v1/ingest/webhook` (`LIVE / OBSERVED`, `VERIFIED`).
- **Future Integration Boundary**: Server-side audio transcription provider interface (e.g. Whisper / Gemini Multimodal Audio) specified in contract (`NOT YET VERIFIED`).
