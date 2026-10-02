use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntegrationStatusItem {
    pub category: String,
    pub name: String,
    pub provider: String,
    pub status: String, // CONNECTED | READ_ONLY | COMMAND_SUPPORTED | FAULTED | NOT_CONFIGURED | LOCAL
    pub is_configured: bool,
    pub last_activity: Option<String>,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntegrationControlCenterOverview {
    pub identity: IntegrationStatusItem,
    pub email: IntegrationStatusItem,
    pub whatsapp: IntegrationStatusItem,
    pub sms: IntegrationStatusItem,
    pub equipment: IntegrationStatusItem,
    pub storage: IntegrationStatusItem,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationalReportMetrics {
    pub period: String,
    pub requests_received: usize,
    pub requests_resolved: usize,
    pub avg_response_time_minutes: f64,
    pub avg_resolution_time_minutes: f64,
    pub sla_adherence_percent: f64,
    pub sla_breach_count: usize,
    pub technician_workload_count: usize,
    pub verification_pass_rate_percent: f64,
    pub rework_rate_percent: f64,
    pub recurrence_rate_percent: f64,
    pub preventive_maintenance_completion_percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnboardingChecklistItem {
    pub id: String,
    pub label: String,
    pub is_ready: bool,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemReadinessChecklist {
    pub overall_status: String, // READY_FOR_PILOT | PENDING_CONFIGURATION
    pub items: Vec<OnboardingChecklistItem>,
}
