# Integration Boundaries & Adapter Statuses

## Status Matrix

| Boundary | Provider | Mode / Status | Required Credentials | Fallback Strategy |
|---|---|---|---|---|
| **Identity / SSO** | Local / OIDC | `LOCAL` or `CONNECTED` | `OIDC_ISSUER_URL`, `OIDC_CLIENT_ID` | Local authentication with SQLite sessions |
| **Email** | SMTP / SendGrid | `NOT_CONFIGURED` or `CONNECTED` | `SMTP_HOST`, `SMTP_PORT`, `SMTP_USERNAME` | In-app notification queue |
| **WhatsApp** | Meta Graph API | `NOT_CONFIGURED` or `CONNECTED` | `WHATSAPP_API_KEY`, `WHATSAPP_APP_SECRET` | In-app notification queue |
| **SMS** | Twilio / Gateway | `NOT_CONFIGURED` or `CONNECTED` | `TWILIO_SID`, `SMS_PROVIDER` | In-app notification queue |
| **Equipment / BMS** | BACnet / Modbus | `READ_ONLY` | Hardware Gateway IP & Network Bridge | Technician physical confirmation required |
| **Evidence Storage** | Local Disk / S3 | `LOCAL` or `CONNECTED` | `S3_BUCKET`, `S3_ENDPOINT` | Local disk storage with SHA-256 validation |

Admin users can inspect live boundary statuses at `/app/admin/integrations`.
