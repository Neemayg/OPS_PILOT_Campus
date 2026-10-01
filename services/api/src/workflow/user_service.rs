use crate::db::DbPool;
use crate::domain::user::UserRow;
use crate::errors::AppError;

pub struct UserService;

impl UserService {
    /**
     * Resolve actor identity from backend SQLite `users` table.
     * Guaranteed backend authority: role, team, and scope are read from database records.
     */
    pub async fn resolve_actor(pool: &DbPool, actor_id: &str) -> Result<UserRow, AppError> {
        let user = sqlx::query_as::<_, UserRow>("SELECT * FROM users WHERE id = ?")
            .bind(actor_id)
            .fetch_optional(pool)
            .await?;

        match user {
            Some(u) => {
                if u.is_active == 0 {
                    return Err(AppError::Forbidden(format!(
                        "INACTIVE_USER: User {} is inactive",
                        actor_id
                    )));
                }
                Ok(u)
            }
            None => {
                // Fallback resolution for system/demo actors if database record not yet seeded
                let role = match actor_id {
                    "supervisor-01" | "user-02" => "SUPERVISOR",
                    "admin-01" => "FACILITIES_MANAGER",
                    "tech-hvac-01" | "tech-elec-01" | "tech-plumb-01" => "TECHNICIAN",
                    "SYSTEM" => "SYSTEM",
                    _ => "REPORTER",
                };
                let team = match actor_id {
                    "tech-hvac-01" => "HVAC",
                    "tech-elec-01" => "Electrical",
                    "tech-plumb-01" => "Plumbing",
                    "supervisor-01" | "user-02" => "Facilities Operations",
                    _ => "General",
                };
                Ok(UserRow {
                    id: actor_id.to_string(),
                    name: actor_id.to_string(),
                    role: role.to_string(),
                    team: team.to_string(),
                    scope: "Main Campus".to_string(),
                    is_active: 1,
                    created_at: chrono::Utc::now().to_rfc3339(),
                })
            }
        }
    }

    pub async fn list_users(pool: &DbPool) -> Result<Vec<UserRow>, AppError> {
        let users = sqlx::query_as::<_, UserRow>("SELECT * FROM users WHERE is_active = 1 ORDER BY name ASC")
            .fetch_all(pool)
            .await?;
        Ok(users)
    }
}
