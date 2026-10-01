# AI Intake Quality & Accuracy Evaluation — OpsPilot Phase 14

## Evaluation Parameters

Evaluates Gemini signal extraction accuracy across 120 unique (non-duplicate) trial signals.

## Observed Accuracy Results

| Domain | Accuracy Rate | Notes / Edge Cases |
|---|---|---|
| **Category Extraction** | **95.8% (115/120)** | Accurately categorized HVAC, Electrical, Plumbing |
| **Issue Candidate** | **94.2% (113/120)** | Correctly identified leakage vs thermostat vs electrical fault |
| **Location Parsing** | **91.7% (110/120)** | Parsed Hinglish room references ("Block B Room 204") |
| **Language Metadata** | **98.3% (118/120)** | Identified English vs Hinglish vs Hindi |
| **AI Fallback Frequency** | **1.4% (2/140)** | Degraded gracefully to keyword preset during capacity drop |

## Traceability & Safety
All AI output structures were validated against Rust schema contracts before creating database records.
