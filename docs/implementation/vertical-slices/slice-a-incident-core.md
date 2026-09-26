# OpsPilot — Slice A Specification: Incident Core

## 1. Executive Purpose

**Slice A (Incident Core)** establishes the fundamental operational object in OpsPilot: **The Incident**. It provides a fully validated, deterministic backend pipeline for creating, persisting, auditing, and retrieving incidents in their canonical initial state (`reported`), serving as the contract-backed source of truth for **Founder B's Reporter UI**.

---

## 2. Scope & Implementation Summary

- **Endpoints**:
  - `POST /api/v1/incidents`: Validates signal input, assigns machine ID (`OP-xxxxxx`), enforces canonical initial status (`reported`), and atomically records both the incident and its creation audit event.
  - `GET /api/v1/incidents/{id}`: Retrieves incident by unique ID or returns `404 Not Found`.
  - `GET /api/v1/incidents`: Returns paginated list of incidents ordered by `created_at` descending.
- **Database Model**:
  - `incidents` table: Stores `id`, `raw_signal`, `reporter_id`, `location_id`, `asset_id`, `status`, `created_at`, `updated_at`.
  - `audit_events` table: Stores atomic audit log entry for `INCIDENT_CREATED`.
- **Alembic Migration**: `0001_slice_a` (`services/api/alembic/versions/0001_create_incidents_and_audit.py`).
- **Domain Governance**:
  - Server exclusively controls initial state (`reported`).
  - Clients are forbidden from supplying status or modifying machine IDs during creation (`extra="forbid"` schema policy).

---

## 3. Shared API Contracts for Founder B Handoff

### Request Contract (`POST /api/v1/incidents`)

```json
{
  "raw_signal": "Room 204 ka AC leak kar raha hai",
  "reporter_id": "user-102",
  "location_id": "room-204",
  "asset_id": "ac-204"
}
```

- `raw_signal` (string, required): Natural language or multimodal text report (min length 3).
- `reporter_id` (string, optional): ID of reporting user.
- `location_id` (string, optional): ID of location if known.
- `asset_id` (string, optional): ID of asset if known.

### Response Contract (`201 Created` / `200 OK`)

```json
{
  "id": "OP-849204",
  "raw_signal": "Room 204 ka AC leak kar raha hai",
  "reporter_id": "user-102",
  "location_id": "room-204",
  "asset_id": "ac-204",
  "status": "reported",
  "created_at": "2026-09-26T12:00:00.000000+00:00",
  "updated_at": "2026-09-26T12:00:00.000000+00:00"
}
```

---

## 4. Audit & Transactional Atomicity

Incident creation and creation audit recording execute inside a single database transaction block:

```text
BEGIN
  INSERT INTO incidents ...
  INSERT INTO audit_events (event_type='INCIDENT_CREATED', resource_id=incident_id) ...
COMMIT
```

If either write fails, the transaction is rolled back completely.

---

## 5. Verification & Tests Passed

Automated test suite (`services/api/tests/test_incidents.py`):
- `test_create_incident_success`: Verified creation and DB audit record.
- `test_create_incident_rejects_client_status`: Verified rejection of client status overrides (`422`).
- `test_create_incident_validation_error`: Verified rejection of invalid signals (`422`).
- `test_get_incident_by_id`: Verified retrieval of created incident (`200`).
- `test_get_nonexistent_incident_returns_404`: Verified unknown ID handling (`404`).
- `test_list_incidents_pagination`: Verified deterministic list pagination.

---

## 6. Definition of Done Checklist

- [x] Incident model exists (`IncidentModel`)
- [x] Migration exists (`0001_slice_a`)
- [x] `POST /api/v1/incidents` works
- [x] `GET /api/v1/incidents/{id}` works
- [x] `GET /api/v1/incidents` list works
- [x] Server assigns canonical initial state (`reported`)
- [x] Client cannot set status or override IDs
- [x] Incident persistence verified
- [x] Creation audit is atomic with incident creation
- [x] OpenAPI spec and JSON schemas updated
- [x] Founder B contract handoff documented
- [x] Unit & integration tests pass (11/11 passed)
