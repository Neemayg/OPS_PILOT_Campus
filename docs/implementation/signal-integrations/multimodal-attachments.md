# Multimodal Attachments & Image Intake — OpsPilot Phase 13

## Signal Attachment Metadata
Incoming signals can carry attachment metadata (images, photos, sensor diagrams):

```json
{
  "attachment_type": "Photo",
  "storage_reference": "storage://evidence/AC-204-leak.jpg",
  "mime_type": "image/jpeg",
  "file_size": 1048576,
  "checksum": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
}
```

## AI Evidence Analysis
- Gemini analyzes attached photos during understanding and evidence verification stages.
- Observations (`completion_cues`, `risk_cues`) persist in `evidence_analyses`.
- Image interpretation produces proposals; final verification requires supervisor approval.
