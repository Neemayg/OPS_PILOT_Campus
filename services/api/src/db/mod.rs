use sqlx::{sqlite::SqlitePoolOptions, Pool, Sqlite};
use tracing::info;

pub type DbPool = Pool<Sqlite>;

pub async fn init_db(database_url: &str) -> Result<DbPool, sqlx::Error> {
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;

    run_migrations(&pool).await?;

    info!("Database initialized successfully");
    Ok(pool)
}

async fn run_migrations(pool: &DbPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS incidents (
            id TEXT PRIMARY KEY,
            raw_signal TEXT NOT NULL,
            reporter_id TEXT,
            location_id TEXT,
            asset_id TEXT,
            status TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_incidents_status ON incidents (status);
        CREATE INDEX IF NOT EXISTS ix_incidents_location_id ON incidents (location_id);
        CREATE INDEX IF NOT EXISTS ix_incidents_asset_id ON incidents (asset_id);

        CREATE TABLE IF NOT EXISTS audit_events (
            id TEXT PRIMARY KEY,
            event_type TEXT NOT NULL,
            resource_type TEXT NOT NULL,
            resource_id TEXT NOT NULL,
            actor_id TEXT NOT NULL,
            timestamp TEXT NOT NULL,
            details TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS ix_audit_events_event_type ON audit_events (event_type);
        CREATE INDEX IF NOT EXISTS ix_audit_events_resource_id ON audit_events (resource_id);

        CREATE TABLE IF NOT EXISTS incident_understandings (
            id TEXT PRIMARY KEY,
            incident_id TEXT NOT NULL,
            model_provider TEXT NOT NULL,
            model_version TEXT NOT NULL,
            project_id TEXT NOT NULL,
            prompt_version TEXT NOT NULL,
            summary TEXT NOT NULL,
            language TEXT NOT NULL,
            category_candidate TEXT,
            issue_candidate TEXT,
            location_candidate TEXT NOT NULL,
            asset_candidate TEXT NOT NULL,
            structured_payload TEXT NOT NULL,
            confidence REAL NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (incident_id) REFERENCES incidents (id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS ix_incident_understandings_incident_id ON incident_understandings (incident_id);

        CREATE TABLE IF NOT EXISTS incident_contexts (
            id TEXT PRIMARY KEY,
            incident_id TEXT NOT NULL,
            context_version TEXT NOT NULL,
            knowledge_version TEXT NOT NULL,
            resolved_entities TEXT NOT NULL,
            relationships TEXT NOT NULL,
            relevant_facts TEXT NOT NULL,
            procedures TEXT NOT NULL,
            policies TEXT NOT NULL,
            people TEXT NOT NULL,
            assets TEXT NOT NULL,
            history TEXT NOT NULL,
            evidence TEXT NOT NULL,
            uncertainties TEXT NOT NULL,
            structured_payload TEXT NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (incident_id) REFERENCES incidents (id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS ix_incident_contexts_incident_id ON incident_contexts (incident_id);

        CREATE TABLE IF NOT EXISTS incident_decisions (
            id TEXT PRIMARY KEY,
            incident_id TEXT NOT NULL,
            context_id TEXT NOT NULL,
            model_provider TEXT NOT NULL,
            model_version TEXT NOT NULL,
            preset_version TEXT NOT NULL,
            recommended_priority TEXT NOT NULL,
            recommended_routing TEXT NOT NULL,
            requires_approval INTEGER NOT NULL,
            escalation_level TEXT NOT NULL,
            confidence REAL NOT NULL,
            reasoning TEXT NOT NULL,
            structured_payload TEXT NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (incident_id) REFERENCES incidents (id) ON DELETE CASCADE,
            FOREIGN KEY (context_id) REFERENCES incident_contexts (id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS ix_incident_decisions_incident_id ON incident_decisions (incident_id);
        "#,
    )
    .execute(pool)
    .await?;

    Ok(())
}
