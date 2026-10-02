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
            Some(row) => AuthUser {
                id: row.get("id"),
                name: row.get("name"),
                email: format!("{}@opspilot.internal", row.get::<String, _>("id")),
                role: row.get("role"),
                department: row.get::<String, _>("scope"),
                team: row.get("team"),
                tenant_id: "default_org".to_string(),
                is_active: row.get::<i64, _>("is_active") == 1,
                created_at: now.to_rfc3339(),
            },
            None => {
                let role = UserRole::from_str(&requested_role).to_string();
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
                    role,
                    department: dept.to_string(),
                    team,
                    tenant_id: "default_org".to_string(),
                    is_active: true,
                    created_at: now.to_rfc3339(),
                };

                // Seed user into DB
                let _ = sqlx::query(
                    "INSERT OR REPLACE INTO users (id, name, role, team, scope, is_active, created_at) VALUES (?, ?, ?, ?, ?, 1, ?)"
                )
                .bind(&u.id)
                .bind(&u.name)
                .bind(&u.role)
                .bind(&u.team)
                .bind(&u.department)
                .bind(&u.created_at)
                .execute(&*self.pool)
                .await;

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

        if let Some(row) = session_row {
            let user_id: String = row.get("user_id");
            let user_row = sqlx::query(
                "SELECT id, name, role, team, scope, is_active FROM users WHERE id = ?"
            )
            .bind(&user_id)
            .fetch_optional(&*self.pool)
            .await
            .map_err(|e| format!("DB error fetching user: {}", e))?;

            if let Some(r) = user_row {
                return Ok(AuthUser {
                    id: r.get("id"),
                    name: r.get("name"),
                    email: format!("{}@opspilot.internal", r.get::<String, _>("id")),
                    role: r.get("role"),
                    department: r.get::<String, _>("scope"),
                    team: r.get("team"),
                    tenant_id: "default_org".to_string(),
                    is_active: r.get::<i64, _>("is_active") == 1,
                    created_at: Utc::now().to_rfc3339(),
                });
            }
        }

        // Pattern resolution for explicit demo tokens when session missing in DB
        let lower = token.to_lowercase();
        let (id, name, role, dept, team) = if lower.contains("admin-demo") || lower.contains("sess-admin") {
            ("admin-principal", "Principal Admin", "ADMIN", "IT Infrastructure", None)
        } else if lower.contains("supervisor-demo") || lower.contains("sess-supervisor") {
            ("supervisor-ravi", "Ravi Kumar (Supervisor)", "SUPERVISOR", "HVAC Operations", Some("HVAC Team".to_string()))
        } else if lower.contains("manager-demo") || lower.contains("sess-manager") {
            ("manager-sarah", "Sarah Jenkins (Manager)", "TRIAGE_MANAGER", "Facility Management", Some("Facility Ops".to_string()))
        } else if lower.contains("tech-demo") || lower.contains("sess-tech") {
            ("technician-dave", "Dave Miller (Technician)", "TECHNICIAN", "HVAC Maintenance", Some("HVAC Team".to_string()))
        } else if lower.contains("reporter-demo") || lower.contains("sess-reporter") || lower == "sess-default-reporter" {
            ("reporter-teacher", "Prof. Ananya Sharma", "REPORTER", "Academic Department", None)
        } else {
            return Err("Invalid or expired session token".to_string());
        };

        Ok(AuthUser {
            id: id.to_string(),
            name: name.to_string(),
            email: format!("{}@opspilot.internal", id),
            role: role.to_string(),
            department: dept.to_string(),
            team,
            tenant_id: "default_org".to_string(),
            is_active: true,
            created_at: Utc::now().to_rfc3339(),
        })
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
}
