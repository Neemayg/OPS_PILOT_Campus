use crate::db::DbPool;
use crate::errors::AppError;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tracing::info;
use uuid::Uuid;

use tokio::sync::broadcast;

#[derive(Clone)]
pub struct EventBroadcaster {
    sender: broadcast::Sender<DomainEventRecord>,
}

impl EventBroadcaster {
    pub fn new() -> Self {
        let (sender, _) = broadcast::channel(1024);
        Self { sender }
    }

    pub fn send(&self, event: DomainEventRecord) {
        let _ = self.sender.send(event);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<DomainEventRecord> {
        self.sender.subscribe()
    }
}

impl Default for EventBroadcaster {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DomainEventRecord {
    pub id: String,
    pub event_type: String,
    pub aggregate_type: String,
    pub aggregate_id: String,
    pub actor_id: String,
    pub correlation_id: String,
    pub causation_id: Option<String>,
    pub version: String,
    pub payload: Value,
    pub created_at: String,
    pub processed: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DomainEventType {
    IncidentCreated,
    IncidentUnderstood,
    ContextAssembled,
    DecisionGenerated,
    PolicyEvaluated,
    TaskCreated,
    TaskApproved,
    TaskAssigned,
    TaskStarted,
    TaskCompleted,
    EvidenceSubmitted,
    VerificationEvaluated,
    VerificationApproved,
    OutcomeRecorded,
}

impl std::fmt::Display for DomainEventType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            DomainEventType::IncidentCreated => "INCIDENT_CREATED",
            DomainEventType::IncidentUnderstood => "INCIDENT_UNDERSTOOD",
            DomainEventType::ContextAssembled => "CONTEXT_ASSEMBLED",
            DomainEventType::DecisionGenerated => "DECISION_GENERATED",
            DomainEventType::PolicyEvaluated => "POLICY_EVALUATED",
            DomainEventType::TaskCreated => "TASK_CREATED",
            DomainEventType::TaskApproved => "TASK_APPROVED",
            DomainEventType::TaskAssigned => "TASK_ASSIGNED",
            DomainEventType::TaskStarted => "TASK_STARTED",
            DomainEventType::TaskCompleted => "TASK_COMPLETED",
            DomainEventType::EvidenceSubmitted => "EVIDENCE_SUBMITTED",
            DomainEventType::VerificationEvaluated => "VERIFICATION_EVALUATED",
            DomainEventType::VerificationApproved => "VERIFICATION_APPROVED",
            DomainEventType::OutcomeRecorded => "OUTCOME_RECORDED",
        };
        write!(f, "{}", s)
    }
}

pub async fn log_domain_event(
    pool: &DbPool,
    event_type: DomainEventType,
    aggregate_type: &str,
    aggregate_id: &str,
    actor_id: &str,
    correlation_id: &str,
    causation_id: Option<&str>,
    payload: Value,
) -> Result<String, AppError> {
    let id = format!("evt-{}", Uuid::new_v4().to_string()[..8].to_string());
    let timestamp = Utc::now().to_rfc3339();
    let payload_str = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string());
    let event_type_str = event_type.to_string();

    sqlx::query(
        r#"
        INSERT INTO domain_events (
            id, event_type, aggregate_type, aggregate_id, actor_id,
            correlation_id, causation_id, version, payload, created_at, processed
        )
        VALUES (?, ?, ?, ?, ?, ?, ?, 'v1.0', ?, ?, 0)
        "#,
    )
    .bind(&id)
    .bind(&event_type_str)
    .bind(aggregate_type)
    .bind(aggregate_id)
    .bind(actor_id)
    .bind(correlation_id)
    .bind(causation_id)
    .bind(&payload_str)
    .bind(&timestamp)
    .execute(pool)
    .await?;

    info!(
        event_id = %id,
        event_type = %event_type_str,
        aggregate_id = %aggregate_id,
        correlation_id = %correlation_id,
        "Published transactional domain event"
    );

    Ok(id)
}

pub async fn log_domain_event_tx<'c, E>(
    executor: E,
    event_type: DomainEventType,
    aggregate_type: &str,
    aggregate_id: &str,
    actor_id: &str,
    correlation_id: &str,
    causation_id: Option<&str>,
    payload: Value,
) -> Result<String, AppError>
where
    E: sqlx::Executor<'c, Database = sqlx::Sqlite>,
{
    let id = format!("evt-{}", Uuid::new_v4().to_string()[..8].to_string());
    let timestamp = Utc::now().to_rfc3339();
    let payload_str = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string());
    let event_type_str = event_type.to_string();

    sqlx::query(
        r#"
        INSERT INTO domain_events (
            id, event_type, aggregate_type, aggregate_id, actor_id,
            correlation_id, causation_id, version, payload, created_at, processed
        )
        VALUES (?, ?, ?, ?, ?, ?, ?, 'v1.0', ?, ?, 0)
        "#,
    )
    .bind(&id)
    .bind(&event_type_str)
    .bind(aggregate_type)
    .bind(aggregate_id)
    .bind(actor_id)
    .bind(correlation_id)
    .bind(causation_id)
    .bind(&payload_str)
    .bind(&timestamp)
    .execute(executor)
    .await?;

    info!(
        event_id = %id,
        event_type = %event_type_str,
        aggregate_id = %aggregate_id,
        correlation_id = %correlation_id,
        "Published transactional domain event (tx)"
    );

    Ok(id)
}
