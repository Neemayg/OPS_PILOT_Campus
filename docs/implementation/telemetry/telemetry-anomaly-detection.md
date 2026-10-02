# Telemetry Anomaly Detection & Baseline Evaluation

## 1. Overview

OpsPilot's Telemetry Anomaly Detection Engine processes canonical observations from sensors and evaluates metric deviations against deterministic historical baselines and health rules.

## 2. Detection Rules

1. **`THRESHOLD_DEVIATION`**: Observed value exceeds metric min/max bounds (e.g. humidity $> 65\%$).
2. **`RATE_OF_CHANGE`**: Rapid metric delta over short observation window ($> +40\%$ in 10 minutes).
3. **`SUSTAINED_ABNORMAL`**: Metric remains outside baseline range across $N$ consecutive readings.
4. **`MISSING_HEARTBEAT`**: Zero telemetry or heartbeat received within expected window.

## 3. Schema & Anomaly Report Payload

```json
{
  "id": "anom-1001",
  "sensor_id": "HUM-204",
  "asset_id": "AST-HVAC-204",
  "metric_name": "humidity",
  "observed_value": 86.0,
  "expected_min": 30.0,
  "expected_max": 65.0,
  "detection_rule": "THRESHOLD_DEVIATION",
  "confidence_score": 0.92,
  "explanation": "Observed humidity 86.0% exceeded max expected baseline range (30.0% - 65.0%)",
  "status": "ACTIVE",
  "tenant_id": "default_org",
  "timestamp": "2026-10-02T10:08:00Z"
}
```

## 4. API Endpoints

| Endpoint | Method | Description |
|---|---|---|
| `/api/v1/state/overview` | GET | System-wide environmental state & sensor health summary |
| `/api/v1/state/telemetry` | POST | Ingest telemetry observation & evaluate anomaly rules |
| `/api/v1/state/assets/:id` | GET | 360-degree digital state snapshot for asset |
| `/api/v1/state/assets/:id/timeline` | GET | Auditable state transition timeline |
| `/api/v1/state/what-if-simulation` | POST | Non-destructive simulation of persisted anomaly |
