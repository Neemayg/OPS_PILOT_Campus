use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct UserRow {
    pub id: String,
    pub name: String,
    pub role: String,
    pub team: String,
    pub scope: String,
    pub is_active: i32,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserResponse {
    pub id: String,
    pub name: String,
    pub role: String,
    pub team: String,
    pub scope: String,
    pub is_active: bool,
    pub created_at: String,
}

impl From<UserRow> for UserResponse {
    fn from(row: UserRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            role: row.role,
            team: row.team,
            scope: row.scope,
            is_active: row.is_active != 0,
            created_at: row.created_at,
        }
    }
}
