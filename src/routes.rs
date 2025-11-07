use axum::{
    routing::{delete, get, post, put},
    Router,
};
use sea_orm::DatabaseConnection;
use tower_http::trace::TraceLayer;

use crate::handlers;

pub fn create_routes(db: DatabaseConnection) -> Router {
    // 用户路由
    let user_routes = Router::new()
        .route("/", post(handlers::create_user))
        .route("/", get(handlers::get_users))
        .route("/:id", get(handlers::get_user))
        .route("/:id", put(handlers::update_user))
        .route("/:id", delete(handlers::delete_user))
        .route("/:id/change-password", post(handlers::change_password));

    // 登录
    let login_route = Router::new().route("/login", post(handlers::login));
    let logout_route = Router::new().route("/logout", post(handlers::logout));

    // API 路由
    let api_routes = Router::new()
        .nest("/users", user_routes)
        .nest("/login", login_route)
        .nest("/logout", logout_route)
        .with_state(db);

    // 主路由
    Router::new()
        .nest("/api", api_routes)
        .route("/health", get(health_check))
        .layer(TraceLayer::new_for_http())
}

async fn health_check() -> &'static str {
    "OK"
}