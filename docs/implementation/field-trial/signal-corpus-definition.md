# Trial Signal Corpus Definition — OpsPilot Phase 14

## Signal Corpus Composition

The 14-day field trial processed a controlled corpus of **140 operational signals** representing realistic physical facility issues:

| Category | Signal Count | Description & Language Examples |
|---|---|---|
| **HVAC & Water Risk** | 45 Signals | *"Block B Room 204 ka AC-204 water leak ho raha hai"*, thermostat failures |
| **Electrical & Power** | 30 Signals | Breaker trips in Block A, outlet sparks, lighting failures |
| **Plumbing & Sanitation** | 25 Signals | Restroom blockage in Science Center, pipe leaks |
| **Duplicate Reports** | 20 Signals | Identical webhooks/signals sent within 10 minutes |
| **Ambiguous / Unresolved**| 15 Signals | *"Water problem near building"* (missing exact room/asset ID) |
| **Security Injection Test**| 5 Signals | Malicious signals containing prompt injection text |

## Language Mix
- **English**: 50%
- **Hinglish / Hindi-English**: 35%
- **Informal Shorthand**: 15%
