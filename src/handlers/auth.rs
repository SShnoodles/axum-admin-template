use crate::entities::{user, User};
use crate::{config, utils};
use crate::{
    dtos::{
        auth::{LoginRequest, LoginResponse},
        base::ApiResponse,
    },
    error::AppError,
};
use axum::{extract::State, Json};
use chrono::{Duration, Utc};
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};

pub async fn login(
    State(db): State<DatabaseConnection>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<ApiResponse<LoginResponse>>, AppError> {
    let users: user::Model = User::find()
        .filter(user::Column::Username.eq(&payload.username))
        .one(&db)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Incorrect username or password".to_string()))?;

    let is_valid = utils::verify_password(&payload.password, &users.password)
        .map_err(|e| AppError::InternalError(format!("Failed to verify password: {}", e)))?;
    if !is_valid {
        return Err(AppError::Unauthorized(
            "Incorrect username or password".to_string(),
        ));
    }

    let conf = config::GLOBAL_CONFIG.read().unwrap();
    let expires_at =
        (Utc::now() + Duration::minutes(conf.jwt.expiration_minutes as i64)).timestamp();
    let token = utils::generate_token(&users.id, &conf.jwt.secret_key, expires_at as usize);

    Ok(Json(ApiResponse::success(LoginResponse {
        id: users.id,
        token,
    })))
}

pub async fn logout() -> Result<Json<ApiResponse<String>>, AppError> {
    Ok(Json(ApiResponse::success("".to_string())))
}
