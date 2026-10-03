use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum UserRole {
    Reporter,
    TriageManager,
    Technician,
    Supervisor,
    Admin,
}

impl ToString for UserRole {
    fn to_string(&self) -> String {
        match self {
            UserRole::Reporter => "REPORTER".to_string(),
            UserRole::TriageManager => "TRIAGE_MANAGER".to_string(),
            UserRole::Technician => "TECHNICIAN".to_string(),
            UserRole::Supervisor => "SUPERVISOR".to_string(),
            UserRole::Admin => "ADMIN".to_string(),
        }
    }
}

impl UserRole {
    pub fn from_str(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "REPORTER" | "USER" | "STUDENT" | "TEACHER" => UserRole::Reporter,
            "TRIAGE_MANAGER" | "MANAGER" | "TRIAGE" | "DEPARTMENT_MANAGER" | "FACILITY_MANAGER" => UserRole::TriageManager,
            "TECHNICIAN" | "TECH" | "FIELD_ENGINEER" => UserRole::Technician,
            "SUPERVISOR" | "VERIFIER" | "LEAD_VERIFIER" | "INSPECTOR" => UserRole::Supervisor,
            "ADMIN" | "ADMINISTRATOR" | "SYSTEM_ADMIN" => UserRole::Admin,
            _ => UserRole::Reporter,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthUser {
    pub id: String,
    pub name: String,
    pub email: String,
    pub role: String,
    pub department: String,
    pub team: Option<String>,
    pub tenant_id: String,
    pub is_active: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username_or_email: String,
    pub password: Option<String>,
    pub role_preference: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub session_token: String,
    pub user: AuthUser,
    pub expires_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSession {
    pub token: String,
    pub user_id: String,
    pub role: String,
    pub tenant_id: String,
    pub expires_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateUserRequest {
    pub name: String,
    pub email: String,
    pub role: String,
    pub department: String,
    pub team: Option<String>,
    pub tenant_id: Option<String>,
    pub password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RolePinVerifyRequest {
    pub firebase_uid: Option<String>,
    pub firebase_id_token: Option<String>,
    pub email: String,
    pub display_name: Option<String>,
    pub role: String,
    pub pin: String,
}
