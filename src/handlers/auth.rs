use axum::{extract::State, Json};
use sea_orm::{DatabaseConnection};

use crate::{dtos::{auth::{LoginRequest, LoginResponse}, base::ApiResponse}, error::AppError};

pub async fn login(
    State(db): State<DatabaseConnection>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<ApiResponse<LoginResponse>>, AppError> {
    // TODO
    Ok(Json(ApiResponse::success(LoginResponse {
        id: "".to_string(),
        token: "".to_string(),
    })))
}

pub async fn logout() -> Result<Json<ApiResponse<String>>, AppError> {
    Ok(Json(ApiResponse::success("".to_string())))
}