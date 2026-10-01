# Cross-Signal Correlation Architecture

## 1. Overview

Phase 20 introduces Cross-Signal Correlation and Incident Fusion to OpsPilot:

$$\text{MULTIPLE SIGNALS} \longrightarrow \text{CORRELATE} \longrightarrow \text{UNDERSTAND COMMON EVENT} \longrightarrow \text{FUSE INTO OPERATIONAL INCIDENT} \longrightarrow \text{CONTINUE CLOSED LOOP}$$

OpsPilot evaluates incoming signals across multiple channels (WhatsApp, Email, IoT Telemetry, Next.js PWA, CLI) to detect whether separate incoming reports represent the same underlying operational event.

## 2. Multi-Factor Correlation Model

The Correlation Engine computes a composite confidence score:
$$\text{Confidence} = w_{\text{asset}} \cdot S_{\text{asset}} + w_{\text{location}} \cdot S_{\text{location}} + w_{\text{time}} \cdot S_{\text{time}} + w_{\text{semantic}} \cdot S_{\text{semantic}}$$

Where:
- $w_{\text{asset}} = 0.35$: Asset ID match (1.0 if identical asset IDs, 0.0 otherwise).
- $w_{\text{location}} = 0.25$: Spatial node match (1.0 if identical location IDs, 0.0 otherwise).
- $w_{\text{time}} = 0.20$: Time window proximity (1.0 if $\le 15$ min, 0.6 if $\le 60$ min, 0.1 otherwise).
- $w_{\text{semantic}} = 0.20$: Subsystem / keyword match.

## 3. Correlation States

```
        ┌─────────────────────────────┐
        │     Signal Correlation      │
        └──────────────┬──────────────┘
                       │
       ┌───────────────┼───────────────┐
       ▼               ▼               ▼
 ┌───────────┐ ┌───────────────┐ ┌───────────┐
 │ UNRELATED │ │REQUIRES_REVIEW│ │CORRELATED │
 │ (< 0.55)  │ │ (0.55 - 0.79) │ │ (>= 0.80) │
 └───────────┘ └───────┬───────┘ └─────┬─────┘
                       │               │
                       └───────┬───────┘
                               ▼
                        ┌─────────────┐
                        │    FUSED    │
                        └─────────────┘
```

- **`UNRELATED`**: Low correlation score ($< 0.55$) or different organization tenant.
- **`POSSIBLE_CORRELATION` / `REQUIRES_REVIEW`**: Moderate confidence ($0.55 \le \text{Score} < 0.80$). Requires human operator confirmation.
- **`CORRELATED`**: High confidence ($\ge 0.80$). Eligible for automatic incident fusion if policy permits.
- **`FUSED`**: Fused into canonical operational incident.

## 4. Deterministic Safety Constraints

1. **Strict Tenant Isolation**: Signals from different organizations / tenant IDs can **NEVER** be correlated or fused under any circumstances (enforced in `evaluate_signal_correlation`).
2. **Provenance Preservation**: Source signal records are **NEVER** deleted, overwritten, or modified when fused into a canonical incident.
3. **Ambiguity Visibility**: Ambiguous correlations ($0.55 - 0.79$) are never silently merged; they require human supervisor authorization.
