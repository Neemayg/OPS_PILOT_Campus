# Notification & Operational Event Architecture

## 1. Event Subsystem Overview
OpsPilot routes internal operational events through `services/api/src/domain/operational_events.rs` and `services/api/src/workflow/operational_event_service.rs`. Every state transition (assignment, start, evidence upload, verification pass, rework request) emits an audit event.

## 2. Notification Channels
- `IN_APP`: Real-time notification list for authenticated user roles (`GET /api/v1/notifications`).
- `EMAIL`: Asynchronous email alerts (via Phase 15 email intake boundary).
- `WEBHOOK`: External integration webhooks for enterprise ticketing systems.

## 3. Standard Endpoints
- `GET /api/v1/notifications`: Fetch user notifications.
- `POST /api/v1/notifications/:id/read`: Mark single notification as read.
- `POST /api/v1/notifications/read-all`: Mark all notifications as read.
- `GET /api/v1/operational-events/:entity_id/timeline`: Unified audit timeline.
