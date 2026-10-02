# Database Migrations & Backup Recovery

## Migration Strategy

OpsPilot uses deterministic SQL migration scripts executed via SQLx on startup.

### Key Database Tables:
- `users`: User directory, roles, teams, active statuses.
- `user_sessions`: Bearer session tokens with expiration tracking.
- `incidents`: Authoritative incident records and lifecycle states.
- `tasks`: Work packages, assigned technicians, SOP progress.
- `evidence`: File upload metadata, MIME validation, and SHA-256 checksums.
- `verifications`: Outcome verification rules, criteria traces, verifier roles.
- `operational_events`: Immutable audit trail of all lifecycle state transitions.
- `background_jobs`: Persistent queue for asynchronous notifications and retries.

## Automated Backup Procedures

To take a hot online backup of SQLite in production:

```bash
sqlite3 /var/lib/opspilot/opspilot.db ".backup /var/backups/opspilot/backup_$(date +%Y%m%d_%H%M%S).db"
```
