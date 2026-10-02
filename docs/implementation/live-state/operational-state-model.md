# Live Operational State Model Architecture

## 1. Executive Summary

Phase 22 evolves OpsPilot from an incident-centric system into a continuous operational state intelligence platform:

$$\text{SENSOR} \longrightarrow \text{TELEMETRY ADAPTER} \longrightarrow \text{CANONICAL OBSERVATION} \longrightarrow \text{VALIDATION} \longrightarrow \text{OPERATIONAL STATE}$$

OpsPilot maintains an evolving, auditable 360-degree digital state of assets, locations, environmental conditions, active anomalies, open work packages, and risk signals.

## 2. Operational Status Classifications

- **`HEALTHY`**: All telemetry within normal historical baseline limits; zero active anomalies.
- **`MONITORED`**: Transient readings or minor deviations under automated monitoring.
- **`DEGRADED`**: Active anomaly detected (e.g. humidity 86% vs max baseline 65%); risk elevated.
- **`UNDER_MAINTENANCE`**: Active work package task in progress by assigned field team.
- **`UNAVAILABLE`**: Out of service / severe operational breach.

## 3. Observation Interpretation Pipeline

A raw telemetry reading is **NOT** automatically an incident. Readings follow a 4-tier classification:
1. **`NORMAL_OBSERVATION`**: Values within normal baseline range.
2. **`ANOMALY`**: Value deviates from baseline range or heartbeat is missing.
3. **`SUSPECTED_INCIDENT`**: Anomaly correlated with user report (WhatsApp, Email, PWA).
4. **`CONFIRMED_INCIDENT`**: Verified by field technician / supervisor action.

## 4. Sensor Failure & Health Detection

Explicitly distinguishes:
- **`NORMAL`**: Sensor operating within normal parameters.
- **`STALE_READING`**: Reading timestamp exceeds expected telemetry window.
- **`MISSING_HEARTBEAT`**: Zero heartbeat received; sensor disconnected.
- **`OUT_OF_BOUNDS`**: Reading exceeds physical sensor limits (e.g. temperature $< -50^\circ\text{C}$ or $> 200^\circ\text{C}$).

> [!IMPORTANT]
> A missing sensor reading does **NOT** mean normal operation; it triggers a `MISSING_HEARTBEAT` anomaly alert.
