use axum::{
    extract::{Path, Query, State},
    Json,
};
use sea_orm::{
    ActiveModelTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryOrder, QuerySelect, Set
};

use crate::dtos::base::{ApiResponse, PaginatedResponse, PaginationParams};
use crate::dtos::user::{CreateUserRequest, UpdateUserRequest, UserResponse, ChangePasswordRequest};
use crate::entities::{user, User};
use crate::error::AppError;
use crate::utils;
use uuid::Uuid;

// 创建用户
pub async fn create_user(
    State(db): State<DatabaseConnection>,
    Json(payload): Json<CreateUserRequest>,
) -> Result<Json<ApiResponse<UserResponse>>, AppError> {
    // 验证密码强度
    if payload.password.len() < 6 {
        return Err(AppError::BadRequest(
            "Password must be at least 6 characters long".to_string(),
        ));
    }
    // 加密密码
    let hash_password = utils::hash_password(&payload.password).map_err(|e| AppError::InternalError(format!("Failed to hash password: {}", e)))?;

    let now = chrono::Utc::now().naive_utc();

    let user = user::ActiveModel {
        id: Set(Uuid::now_v7().to_string()),
        username: Set(payload.username),
        real_name: Set(payload.real_name),
        password: Set(hash_password),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    };

    let user = user.insert(&db).await?;

    Ok(Json(ApiResponse::success(UserResponse {
        id: user.id,
        username: user.username,
        real_name: user.real_name,
        created_at: user.created_at.to_string(),
        updated_at: user.updated_at.to_string(),
    })))
}

// 获取所有用户（分页）
pub async fn get_users(
    State(db): State<DatabaseConnection>,
    Query(params): Query<PaginationParams>,
) -> Result<Json<ApiResponse<PaginatedResponse<UserResponse>>>, AppError> {
    // 验证分页参数
    params
        .validate()
        .map_err(|e| AppError::BadRequest(e))?;
    // 获取总数
    let total_items = User::find().count(&db).await?;

    // 分页查询
    let users = User::find()
        .order_by_desc(user::Column::Id)
        .offset(params.offset())
        .limit(params.page_size)
        .all(&db)
        .await?;

    let user_responses: Vec<UserResponse> = users
        .into_iter()
        .map(|u| UserResponse {
            id: u.id,
            username: u.username,
            real_name: u.real_name,
            created_at: u.created_at.to_string(),
            updated_at: u.updated_at.to_string(),
        })
        .collect();

    let response = PaginatedResponse {
        items: user_responses,
        total: total_items,
    };

    Ok(Json(ApiResponse::success(response)))
}

// 根据 ID 获取用户
pub async fn get_user(
    State(db): State<DatabaseConnection>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<UserResponse>>, AppError> {
    let user = User::find_by_id(&id)
        .one(&db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User with id {} not found", &id)))?;

    Ok(Json(ApiResponse::success(UserResponse {
        id: user.id,
        username: user.username,
        real_name: user.real_name,
        created_at: user.created_at.to_string(),
        updated_at: user.updated_at.to_string(),
    })))
}

// 更新用户
pub async fn update_user(
    State(db): State<DatabaseConnection>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateUserRequest>,
) -> Result<Json<ApiResponse<UserResponse>>, AppError> {
    let user = User::find_by_id(&id)
        .one(&db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User with id {} not found", &id)))?;

    let mut user: user::ActiveModel = user.into();

    if let Some(username) = payload.username {
        user.username = Set(username);
    }
    if let Some(real_name) = payload.real_name {
        user.real_name = Set(real_name);
    }
    user.updated_at = Set(chrono::Utc::now().naive_utc());

    let user = user.update(&db).await?;

    Ok(Json(ApiResponse::success(UserResponse {
        id: user.id,
        username: user.username,
        real_name: user.real_name,
        created_at: user.created_at.to_string(),
        updated_at: user.updated_at.to_string(),
    })))
}

// 删除用户
pub async fn delete_user(
    State(db): State<DatabaseConnection>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<String>>, AppError> {
    let result = User::delete_by_id(&id).exec(&db).await?;

    if result.rows_affected == 0 {
        return Err(AppError::NotFound(format!("User with id {} not found", &id)));
    }

    Ok(Json(ApiResponse::success(format!(
        "User with id {} deleted successfully",
        &id
    ))))
}

// 修改密码
pub async fn change_password(
    State(db): State<DatabaseConnection>,
    Path(id): Path<String>,
    Json(payload): Json<ChangePasswordRequest>,
) -> Result<Json<ApiResponse<String>>, AppError> {
    // 查找用户
    let user = User::find_by_id(&id)
        .one(&db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User with id {} not found", &id)))?;

    // 验证旧密码
    let is_valid = utils::verify_password(&payload.old_password, &user.password)
        .map_err(|e| AppError::InternalError(format!("Failed to verify password: {}", e)))?;

    if !is_valid {
        return Err(AppError::BadRequest("Old password is incorrect".to_string()));
    }

    // 验证新密码强度
    if payload.new_password.len() < 6 {
        return Err(AppError::BadRequest(
            "New password must be at least 6 characters long".to_string(),
        ));
    }

    // 检查新密码不能与旧密码相同
    if payload.old_password == payload.new_password {
        return Err(AppError::BadRequest(
            "New password must be different from old password".to_string(),
        ));
    }

    // 加密新密码
    let new_password_hash = utils::hash_password(&payload.new_password)
        .map_err(|e| AppError::InternalError(format!("Failed to hash password: {}", e)))?;

    // 更新密码
    let mut user: user::ActiveModel = user.into();
    user.password = Set(new_password_hash);
    user.updated_at = Set(chrono::Utc::now().naive_utc());
    user.update(&db).await?;

    Ok(Json(ApiResponse::success(
        "Password changed successfully".to_string(),
    )))
}