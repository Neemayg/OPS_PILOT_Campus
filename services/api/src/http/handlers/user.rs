use crate::config::Config;
use crate::db::DbPool;
use crate::domain::user::UserResponse;
use crate::errors::AppError;
use crate::workflow::user_service::UserService;
use axum::{
    extract::{Path, State},
    Json,
};
use std::sync::Arc;

pub async fn list_users(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
) -> Result<Json<Vec<UserResponse>>, AppError> {
    let users = UserService::list_users(&pool).await?;
    let resp: Vec<UserResponse> = users.into_iter().map(UserResponse::from).collect();
    Ok(Json(resp))
}

pub async fn get_user(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    Path(user_id): Path<String>,
) -> Result<Json<UserResponse>, AppError> {
    let user = UserService::resolve_actor(&pool, &user_id).await?;
    Ok(Json(UserResponse::from(user)))
}
