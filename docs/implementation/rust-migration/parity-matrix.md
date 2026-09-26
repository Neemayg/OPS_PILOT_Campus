# OpsPilot Python vs Rust Behavioral Parity Matrix

| Feature / Behavior | Python Implementation | Rust Core Implementation | Parity Verified? |
| :--- | :--- | :--- | :--- |
| **Server Health** | `GET /health` | `GET /health` | YES |
| **Create Incident** | `POST /api/v1/incidents` (Status `reported`) | `POST /api/v1/incidents` (Status `reported`) | YES |
| **Get Incident** | `GET /api/v1/incidents/{id}` | `GET /api/v1/incidents/{id}` | YES |
| **List Incidents** | `GET /api/v1/incidents` | `GET /api/v1/incidents` | YES |
| **Gemini Understanding** | `POST /api/v1/incidents/{id}/understand` | `POST /api/v1/incidents/{id}/understand` | YES |
| **Get Understanding** | `GET /api/v1/incidents/{id}/understand` | `GET /api/v1/incidents/{id}/understand` | YES |
| **OKF Context Bundle** | `POST /api/v1/incidents/{id}/context` | `POST /api/v1/incidents/{id}/context` | YES |
| **Get Context Bundle** | `GET /api/v1/incidents/{id}/context` | `GET /api/v1/incidents/{id}/context` | YES |
| **Laya Decision** | `POST /api/v1/incidents/{id}/decision` | `POST /api/v1/incidents/{id}/decision` | YES |
| **Get Decision** | `GET /api/v1/incidents/{id}/decision` | `GET /api/v1/incidents/{id}/decision` | YES |
| **Audit Logging** | `INCIDENT_CREATED`, `INCIDENT_UNDERSTOOD`, `CONTEXT_ASSEMBLED`, `DECISION_GENERATED` | Same audit events in `audit_events` | YES |
| **Error Handling** | Standard JSON envelope, 404, 422 | Standard JSON envelope, 404, 422 | YES |
