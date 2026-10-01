# OpsPilot Local Offline Data Model

## 1. Local Storage Schema

The local PWA maintains three structured stores in IndexedDB / LocalStorage:

### 1. Cached Server State (`cached_tasks`)
- `task_id`: String
- `title`: String
- `description`: String
- `incident_id`: String
- `status`: String
- `cached_at`: Timestamp

### 2. Durable Pending Operations Queue (`pending_queue`)
- `local_op_id`: String
- `op_type`: `TASK_START` | `TASK_COMPLETE` | `EVIDENCE_UPLOAD`
- `task_id`: String
- `payload`: JSON object
- `status`: `PENDING_SYNC` | `SYNCING` | `CONFIRMED_SERVER` | `CONFLICT`
- `created_at`: Timestamp

### 3. Local Binary Evidence (`local_evidence`)
- `evidence_id`: String
- `task_id`: String
- `mime_type`: String
- `content_base64`: String
- `checksum`: SHA-256 hash string
