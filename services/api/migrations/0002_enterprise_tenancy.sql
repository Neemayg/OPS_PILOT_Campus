-- OpsPilot Migration 0002: Enterprise Tenancy & Multi-Organization Isolation

CREATE TABLE IF NOT EXISTS organizations (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'active',
    created_at TEXT NOT NULL
);

INSERT OR IGNORE INTO organizations (id, name, status, created_at)
VALUES 
    ('org-demo', 'Demo University', 'active', '2026-01-01T00:00:00Z'),
    ('org-acme', 'Acme Industrial Ops', 'active', '2026-01-01T00:00:00Z');

-- Index on existing tables for organization_id multi-tenancy queries
CREATE INDEX IF NOT EXISTS ix_incidents_organization ON incidents (id);
CREATE INDEX IF NOT EXISTS ix_tasks_organization ON tasks (id);
CREATE INDEX IF NOT EXISTS ix_audit_events_organization ON audit_events (id);
