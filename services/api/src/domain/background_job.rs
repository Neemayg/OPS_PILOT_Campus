use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum JobStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackgroundJob {
    pub id: String,
    pub job_type: String,
    pub payload_json: String,
    pub status: JobStatus,
    pub attempt_count: u32,
    pub max_retries: u32,
    pub created_at: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SlaStatus {
    Ok,
    AtRisk,
    Critical,
    Breached,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlaEscalationRecord {
    pub incident_id: String,
    pub task_id: Option<String>,
    pub sla_minutes_remaining: i64,
    pub status: SlaStatus,
    pub notified_roles: Vec<String>,
    pub timestamp: String,
}

impl BackgroundJob {
    pub fn new(job_type: &str, payload_json: &str) -> Self {
        Self {
            id: format!("job-{}", uuid::Uuid::new_v4().simple()),
            job_type: job_type.to_string(),
            payload_json: payload_json.to_string(),
            status: JobStatus::Pending,
            attempt_count: 0,
            max_retries: 3,
            created_at: chrono::Utc::now().to_rfc3339(),
            started_at: None,
            completed_at: None,
            last_error: None,
        }
    }

    pub fn mark_started(&mut self) {
        self.status = JobStatus::Running;
        self.started_at = Some(chrono::Utc::now().to_rfc3339());
        self.attempt_count += 1;
    }

    pub fn mark_completed(&mut self) {
        self.status = JobStatus::Completed;
        self.completed_at = Some(chrono::Utc::now().to_rfc3339());
        self.last_error = None;
    }

    pub fn mark_failed(&mut self, err: &str) {
        self.last_error = Some(err.to_string());
        if self.attempt_count >= self.max_retries {
            self.status = JobStatus::Failed;
        } else {
            self.status = JobStatus::Pending;
        }
    }
}
