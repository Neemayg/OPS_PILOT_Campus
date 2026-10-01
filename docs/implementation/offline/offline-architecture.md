# OpsPilot Offline Architecture

## 1. Offline & Synchronization Architecture

```text
               Next.js PWA Field Application
                             │
            ┌────────────────┴────────────────┐
            ▼                                 ▼
   Local Offline Cache               Durable Sync Queue
  ├── Assigned Tasks List           ├── Pending Evidence Uploads
  ├── Incident Context              └── Pending Task Completion
  └── SOP Instructions                        │
            │                                 │
            └────────────────┬────────────────┘
                             │
                             ▼
                Offline Sync Engine (`offlineSync.ts`)
                             │ (On Reconnect)
                             ▼
               OpsPilot Rust Axum Backend
  ├── 1. Authoritative Identity Resolution
  ├── 2. Idempotency Check (`source_event_id` / `local_op_id`)
  ├── 3. Policy Engine Validation
  └── 4. Transactional Persistence & Server Confirmation
```

---

## 2. Server Confirmation & UI Badging

The PWA explicitly marks every item state:
- **`CONFIRMED_SERVER`**: Green badge indicating verified backend record.
- **`PENDING_SYNC`**: Yellow badge indicating local operation waiting for network reconnect.
- **`CONFLICT`**: Red badge indicating state mismatch requiring operator review.
