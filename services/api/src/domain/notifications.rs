use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notification {
    pub id: String,
    pub recipient_user_id: String,
    pub title: String,
    pub message: String,
    pub notification_type: String, // TASK_ASSIGNED, SLA_RISK, REWORK_REQUESTED, VERIFICATION_PASSED, INCIDENT_RESOLVED
    pub reference_entity_type: String, // INCIDENT, TASK, WORK_PACKAGE
    pub reference_entity_id: String,
    pub is_read: bool,
    pub channel: String, // IN_APP, EMAIL, WEBHOOK
    pub tenant_id: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationPreference {
    pub user_id: String,
    pub in_app_enabled: bool,
    pub email_enabled: bool,
    pub webhook_url: Option<String>,
}
