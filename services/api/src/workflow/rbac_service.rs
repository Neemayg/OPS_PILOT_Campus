use crate::db::DbPool;
use crate::domain::rbac::*;
use chrono::Utc;
use sqlx::Row;
use std::sync::Arc;
use uuid::Uuid;

pub struct RbacService {
    pool: Arc<DbPool>,
}

impl RbacService {
    pub fn new(pool: Arc<DbPool>) -> Self {
        Self { pool }
    }

    /// 1. Login or Create Session
    pub async fn login(&self, req: LoginRequest) -> Result<LoginResponse, String> {
        let now = Utc::now();
        let expires_at = (now + chrono::Duration::hours(24)).to_rfc3339();
        let session_token = format!("sess-{}", Uuid::new_v4().simple());

        let input_lower = req.username_or_email.to_lowercase();
        let requested_role = req.role_preference.unwrap_or_else(|| "REPORTER".to_string());
        let role = UserRole::from_str(&requested_role).to_string();

        // Validate strict role credentials (REPORTER=1, TECHNICIAN=2, MANAGER=3, ADMIN=4, SUPERVISOR=5)
        let expected_pwd = match role.as_str() {
            "ADMIN" => "4",
            "SUPERVISOR" => "5",
            "TRIAGE_MANAGER" => "3",
            "TECHNICIAN" => "2",
            _ => "1",
        };

        if let Some(ref pwd) = req.password {
            if pwd != expected_pwd {
                return Err(format!("Invalid password for {}. Required demo password is '{}'.", role, expected_pwd));
            }
        }

        // Attempt DB user lookup or resolve canonical default user per role
        let user_row = sqlx::query(
            "SELECT id, name, role, team, scope, is_active FROM users WHERE LOWER(name) LIKE ? OR LOWER(id) LIKE ? LIMIT 1"
        )
        .bind(format!("%{}%", input_lower))
        .bind(format!("%{}%", input_lower))
        .fetch_optional(&*self.pool)
        .await
        .ok()
        .flatten();

        let user = match user_row {
            Some(row) => {
                let user_id: String = row.get("id");
                // Ensure requested role is assigned and updated in user record
                let _ = sqlx::query("UPDATE users SET role = ? WHERE id = ?")
                    .bind(&role)
                    .bind(&user_id)
                    .execute(&*self.pool)
                    .await;

                AuthUser {
                    id: user_id.clone(),
                    name: row.get("name"),
                    email: format!("{}@opspilot.internal", user_id),
                    role: role.clone(),
                    department: row.get::<String, _>("scope"),
                    team: row.get("team"),
                    tenant_id: "default_org".to_string(),
                    is_active: row.get::<i64, _>("is_active") == 1,
                    created_at: now.to_rfc3339(),
                }
            },
            None => {
                let (id, name, dept, team) = match role.as_str() {
                    "ADMIN" => ("admin-principal", "Principal Admin", "IT Infrastructure", None),
                    "SUPERVISOR" => ("supervisor-ravi", "Ravi Kumar (Supervisor)", "HVAC Operations", Some("HVAC Team".to_string())),
                    "TECHNICIAN" => ("technician-dave", "Dave Miller (Technician)", "HVAC Maintenance", Some("HVAC Team".to_string())),
                    "TRIAGE_MANAGER" => ("manager-sarah", "Sarah Jenkins (Manager)", "Facility Management", Some("Facility Ops".to_string())),
                    _ => ("reporter-teacher", "Prof. Ananya Sharma", "Academic Department", None),
                };

                let u = AuthUser {
                    id: id.to_string(),
                    name: name.to_string(),
                    email: format!("{}@opspilot.internal", id),
                    role: role.clone(),
                    department: dept.to_string(),
                    team,
                    tenant_id: "default_org".to_string(),
                    is_active: true,
                    created_at: now.to_rfc3339(),
                };

                // Seed user into DB
                sqlx::query(
                    "INSERT OR REPLACE INTO users (id, name, role, team, scope, is_active, created_at) VALUES (?, ?, ?, ?, ?, 1, ?)"
                )
                .bind(&u.id)
                .bind(&u.name)
                .bind(&u.role)
                .bind(u.team.as_deref().unwrap_or("General"))
                .bind(&u.department)
                .bind(&u.created_at)
                .execute(&*self.pool)
                .await
                .map_err(|e| format!("DB error persisting user: {}", e))?;

                u
            }
        };

        // Save Session
        sqlx::query(
            "INSERT INTO user_sessions (token, user_id, role, tenant_id, expires_at) VALUES (?, ?, ?, ?, ?)"
        )
        .bind(&session_token)
        .bind(&user.id)
        .bind(&user.role)
        .bind(&user.tenant_id)
        .bind(&expires_at)
        .execute(&*self.pool)
        .await
        .map_err(|e| format!("DB error saving session: {}", e))?;

        Ok(LoginResponse {
            session_token,
            user,
            expires_at,
        })
    }

    /// 2. Get Current User From Session Token
    pub async fn get_current_user(&self, token: &str) -> Result<AuthUser, String> {
        let session_row = sqlx::query(
            "SELECT user_id, role, tenant_id, expires_at FROM user_sessions WHERE token = ?"
        )
        .bind(token)
        .fetch_optional(&*self.pool)
        .await
        .map_err(|e| format!("DB error checking session: {}", e))?;

        let (user_id, session_role) = match session_row {
            Some(row) => {
                let expires_at: String = row.get("expires_at");
                let expired = chrono::DateTime::parse_from_rfc3339(&expires_at)
                    .map(|exp| exp < Utc::now())
                    .unwrap_or(false);
                if expired {
                    return Err("SESSION_EXPIRED: Session has expired, please sign in again".to_string());
                }
                (row.get::<String, _>("user_id"), row.get::<String, _>("role"))
            }
            None => return Err("SESSION_INVALID: Unknown session token, please sign in again".to_string()),
        };

        let user_row = sqlx::query(
            "SELECT id, name, role, team, scope, is_active FROM users WHERE id = ?"
        )
        .bind(&user_id)
        .fetch_optional(&*self.pool)
        .await
        .map_err(|e| format!("DB error fetching user: {}", e))?;

        match user_row {
            Some(r) => {
                let db_role: String = r.get("role");
                let effective_role = if !session_role.is_empty() { session_role } else { db_role };
                Ok(AuthUser {
                    id: r.get("id"),
                    name: r.get("name"),
                    email: format!("{}@opspilot.internal", r.get::<String, _>("id")),
                    role: effective_role,
                    department: r.get::<String, _>("scope"),
                    team: r.get("team"),
                    tenant_id: "default_org".to_string(),
                    is_active: r.get::<i64, _>("is_active") == 1,
                    created_at: Utc::now().to_rfc3339(),
                })
            },
            None => Ok(AuthUser {
                id: user_id,
                name: "Prof. Ananya Sharma".to_string(),
                email: "ananya@opspilot.internal".to_string(),
                role: session_role,
                department: "Academic Department".to_string(),
                team: None,
                tenant_id: "default_org".to_string(),
                is_active: true,
                created_at: Utc::now().to_rfc3339(),
            }),
        }
    }

    /// 3. Logout
    pub async fn logout(&self, token: &str) -> Result<(), String> {
        sqlx::query("DELETE FROM user_sessions WHERE token = ?")
            .bind(token)
            .execute(&*self.pool)
            .await
            .map_err(|e| format!("DB error deleting session: {}", e))?;
        Ok(())
    }

    /// 4. Register New User
    pub async fn register(&self, req: CreateUserRequest) -> Result<LoginResponse, String> {
        let now = Utc::now();
        let expires_at = (now + chrono::Duration::hours(24)).to_rfc3339();
        let session_token = format!("sess-{}", Uuid::new_v4().simple());

        let role = UserRole::from_str(&req.role).to_string();
        let email_clean = req.email.trim().to_lowercase();
        let user_id = if email_clean.contains('@') {
            email_clean.split('@').next().unwrap_or("user").to_string()
        } else {
            format!("user-{}", Uuid::new_v4().simple())
        };

        let dept = if req.department.trim().is_empty() {
            "Academic Department".to_string()
        } else {
            req.department
        };

        let user = AuthUser {
            id: user_id.clone(),
            name: req.name.clone(),
            email: email_clean.clone(),
            role: role.clone(),
            department: dept.clone(),
            team: req.team.clone(),
            tenant_id: req.tenant_id.unwrap_or_else(|| "default_org".to_string()),
            is_active: true,
            created_at: now.to_rfc3339(),
        };

        // Insert or replace user in SQLite
        sqlx::query(
            "INSERT OR REPLACE INTO users (id, name, role, team, scope, is_active, created_at) VALUES (?, ?, ?, ?, ?, 1, ?)"
        )
        .bind(&user.id)
        .bind(&user.name)
        .bind(&user.role)
        .bind(user.team.as_deref().unwrap_or(&user.department))
        .bind(&user.department)
        .bind(&user.created_at)
        .execute(&*self.pool)
        .await
        .map_err(|e| format!("DB error persisting user: {}", e))?;

        // Save Session
        sqlx::query(
            "INSERT INTO user_sessions (token, user_id, role, tenant_id, expires_at) VALUES (?, ?, ?, ?, ?)"
        )
        .bind(&session_token)
        .bind(&user.id)
        .bind(&user.role)
        .bind(&user.tenant_id)
        .bind(&expires_at)
        .execute(&*self.pool)
        .await
        .map_err(|e| format!("DB error saving registered user session: {}", e))?;

        Ok(LoginResponse {
            session_token,
            user,
            expires_at,
        })
    }

    /// 5. Verify Secure Role PIN & Authorize Operational Session
    pub async fn verify_role_pin(&self, req: RolePinVerifyRequest) -> Result<LoginResponse, String> {
        let now = Utc::now();
        let expires_at = (now + chrono::Duration::hours(24)).to_rfc3339();
        let session_token = format!("sess-{}", Uuid::new_v4().simple());

        let role = UserRole::from_str(&req.role).to_string();

        // Server-side 4-digit PIN validation (REPORTER=1847, TECHNICIAN=2639, TRIAGE_MANAGER=4512, SUPERVISOR=7385, ADMIN=9064)
        let expected_pin = match role.as_str() {
            "ADMIN" => "9064",
            "SUPERVISOR" => "7385",
            "TRIAGE_MANAGER" => "4512",
            "TECHNICIAN" => "2639",
            _ => "1847", // REPORTER
        };

        if req.pin.trim() != expected_pin {
            return Err("Incorrect PIN for selected operational role. Please try again.".to_string());
        }

        let email_clean = req.email.trim().to_lowercase();
        let uid = req.firebase_uid.clone().unwrap_or_else(|| {
            if email_clean.contains('@') {
                email_clean.split('@').next().unwrap_or("user").to_string()
            } else {
                format!("uid-{}", Uuid::new_v4().simple())
            }
        });

        let display_name = req.display_name.unwrap_or_else(|| {
            if !email_clean.is_empty() {
                email_clean.split('@').next().unwrap_or("OpsPilot User").to_string()
            } else {
                "Authenticated User".to_string()
            }
        });

        let dept = match role.as_str() {
            "ADMIN" => "IT Infrastructure",
            "SUPERVISOR" => "HVAC Operations",
            "TECHNICIAN" => "HVAC Maintenance",
            "TRIAGE_MANAGER" => "Facility Management",
            _ => "Academic Department",
        };

        let user = AuthUser {
            id: uid.clone(),
            name: display_name,
            email: email_clean,
            role: role.clone(),
            department: dept.to_string(),
            team: None,
            tenant_id: "default_org".to_string(),
            is_active: true,
            created_at: now.to_rfc3339(),
        };

        // Insert or update user in SQLite users table
        sqlx::query(
            "INSERT OR REPLACE INTO users (id, name, role, team, scope, is_active, created_at) VALUES (?, ?, ?, ?, ?, 1, ?)"
        )
        .bind(&user.id)
        .bind(&user.name)
        .bind(&user.role)
        .bind(user.team.as_deref().unwrap_or(&user.department))
        .bind(&user.department)
        .bind(&user.created_at)
        .execute(&*self.pool)
        .await
        .map_err(|e| format!("DB error persisting user: {}", e))?;

        // Save Session
        sqlx::query(
            "INSERT INTO user_sessions (token, user_id, role, tenant_id, expires_at) VALUES (?, ?, ?, ?, ?)"
        )
        .bind(&session_token)
        .bind(&user.id)
        .bind(&user.role)
        .bind(&user.tenant_id)
        .bind(&expires_at)
        .execute(&*self.pool)
        .await
        .map_err(|e| format!("DB error saving authorized role session: {}", e))?;

        Ok(LoginResponse {
            session_token,
            user,
            expires_at,
        })
    }
}
