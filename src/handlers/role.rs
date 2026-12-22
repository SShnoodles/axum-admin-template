use axum::{
    extract::{Path, State},
    Json,
};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, Set,
};
use uuid::Uuid;

use crate::dtos::base::ApiResponse;
use crate::dtos::role::{CreateRoleRequest, RoleResponse, UpdateRoleRequest};
use crate::entities::{role, Role};
use crate::error::AppError;

fn to_response(role: role::Model) -> RoleResponse {
    RoleResponse {
        id: role.id,
        name: role.name,
        code: role.code,
        created_at: role.created_at.to_string(),
        updated_at: role.updated_at.to_string(),
    }
}

// Create a role
pub async fn create_role(
    State(db): State<DatabaseConnection>,
    Json(payload): Json<CreateRoleRequest>,
) -> Result<Json<ApiResponse<RoleResponse>>, AppError> {
    if payload.name.trim().is_empty() || payload.code.trim().is_empty() {
        return Err(AppError::BadRequest(
            "Role name and code cannot be empty".to_string(),
        ));
    }

    let existing_role = Role::find()
        .filter(role::Column::Code.eq(&payload.code))
        .one(&db)
        .await?;

    if existing_role.is_some() {
        return Err(AppError::BadRequest("Role code already exists".to_string()));
    }

    let now = chrono::Utc::now().naive_utc();
    let role = role::ActiveModel {
        id: Set(Uuid::now_v7().to_string()),
        name: Set(payload.name),
        code: Set(payload.code),
        created_at: Set(now),
        updated_at: Set(now),
    };
    let role = role.insert(&db).await?;

    Ok(Json(ApiResponse::success(to_response(role))))
}

// Get all roles
pub async fn get_roles(
    State(db): State<DatabaseConnection>,
) -> Result<Json<ApiResponse<Vec<RoleResponse>>>, AppError> {
    let roles = Role::find()
        .order_by_desc(role::Column::CreatedAt)
        .all(&db)
        .await?;
    let role_responses = roles.into_iter().map(to_response).collect();
    Ok(Json(ApiResponse::success(role_responses)))
}

// Get a role by ID
pub async fn get_role(
    State(db): State<DatabaseConnection>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<RoleResponse>>, AppError> {
    let role = Role::find_by_id(&id)
        .one(&db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Role with id {} not found", &id)))?;

    Ok(Json(ApiResponse::success(to_response(role))))
}

// Update a role
pub async fn update_role(
    State(db): State<DatabaseConnection>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateRoleRequest>,
) -> Result<Json<ApiResponse<RoleResponse>>, AppError> {
    let role = Role::find_by_id(&id)
        .one(&db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Role with id {} not found", &id)))?;

    let mut role: role::ActiveModel = role.into();

    if let Some(name) = payload.name {
        role.name = Set(name);
    }
    if let Some(code) = payload.code {
        let existing_role = Role::find()
            .filter(role::Column::Code.eq(&code))
            .filter(role::Column::Id.ne(&id))
            .one(&db)
            .await?;

        if existing_role.is_some() {
            return Err(AppError::BadRequest("Role code already exists".to_string()));
        }
        role.code = Set(code);
    }
    role.updated_at = Set(chrono::Utc::now().naive_utc());

    let role = role.update(&db).await?;

    Ok(Json(ApiResponse::success(to_response(role))))
}

// Delete a role
pub async fn delete_role(
    State(db): State<DatabaseConnection>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<String>>, AppError> {
    let result = Role::delete_by_id(&id).exec(&db).await?;

    if result.rows_affected == 0 {
        return Err(AppError::NotFound(format!(
            "Role with id {} not found",
            &id
        )));
    }

    Ok(Json(ApiResponse::success(format!(
        "Role with id {} deleted successfully",
        &id
    ))))
}
