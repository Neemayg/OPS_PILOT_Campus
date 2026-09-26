use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    PendingApproval,
    Open,
    Assigned,
    InProgress,
    AwaitingVerification,
}

impl TaskStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TaskStatus::PendingApproval => "pending_approval",
            TaskStatus::Open => "open",
            TaskStatus::Assigned => "assigned",
            TaskStatus::InProgress => "in_progress",
            TaskStatus::AwaitingVerification => "awaiting_verification",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "pending_approval" | "proposed" | "pending" => TaskStatus::PendingApproval,
            "open" | "approved" | "executable" => TaskStatus::Open,
            "assigned" => TaskStatus::Assigned,
            "in_progress" | "started" => TaskStatus::InProgress,
            "awaiting_verification" | "completed" => TaskStatus::AwaitingVerification,
            _ => TaskStatus::Open,
        }
    }
}

impl ToString for TaskStatus {
    fn to_string(&self) -> String {
        self.as_str().to_string()
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct TaskRow {
    pub id: String,
    pub incident_id: String,
    pub policy_evaluation_id: String,
    pub decision_id: String,
    pub context_id: String,
    pub title: String,
    pub description: String,
    pub assigned_to: Option<String>,
    pub assigned_by: Option<String>,
    pub required_role: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct TaskApprovalRow {
    pub id: String,
    pub task_id: String,
    pub incident_id: String,
    pub approver_id: String,
    pub approver_role: String,
    pub approval_status: String,
    pub comments: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct TaskNotificationRow {
    pub id: String,
    pub task_id: String,
    pub recipient_id: String,
    pub channel: String,
    pub message: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CreateTaskRequest {
    pub title: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AssignTaskRequest {
    pub assignee_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ApproveTaskRequest {
    pub comments: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TaskApprovalResponse {
    pub id: String,
    pub task_id: String,
    pub incident_id: String,
    pub approver_id: String,
    pub approver_role: String,
    pub approval_status: String,
    pub comments: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TaskNotificationResponse {
    pub id: String,
    pub task_id: String,
    pub recipient_id: String,
    pub channel: String,
    pub message: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TaskResponse {
    pub id: String,
    pub incident_id: String,
    pub policy_evaluation_id: String,
    pub decision_id: String,
    pub context_id: String,
    pub title: String,
    pub description: String,
    pub assigned_to: Option<String>,
    pub assigned_by: Option<String>,
    pub required_role: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub approvals: Vec<TaskApprovalResponse>,
    pub notifications: Vec<TaskNotificationResponse>,
}
