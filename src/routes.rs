use axum::{
    routing::{delete, get, post, put},
    Router,
};
use sea_orm::DatabaseConnection;
use tower_http::trace::TraceLayer;

use crate::{handlers, web};

pub fn create_routes(db: DatabaseConnection) -> Router {
    // User routes
    let user_routes = Router::new()
        .route("/", post(handlers::create_user))
        .route("/", get(handlers::get_users))
        .route("/{id}", get(handlers::get_user))
        .route("/{id}", put(handlers::update_user))
        .route("/{id}", delete(handlers::delete_user))
        .route("/{id}/change-password", post(handlers::change_password));

    // Role routes
    let role_routes = Router::new()
        .route("/", post(handlers::create_role))
        .route("/", get(handlers::get_roles))
        .route("/{id}", get(handlers::get_role))
        .route("/{id}", put(handlers::update_role))
        .route("/{id}", delete(handlers::delete_role));

    // Auth routes
    let login_route = Router::new()
        .route("/login", post(handlers::login))
        .route("/logout", post(handlers::logout));

    // API routes
    let api_routes = Router::new()
        .nest("/users", user_routes)
        .nest("/roles", role_routes)
        .nest("/auth", login_route)
        .with_state(db);

    // Root router
    Router::new()
        .nest("/api", api_routes)
        .route("/health", get(health_check))
        .fallback(web::serve_embedded)
        .layer(TraceLayer::new_for_http())
}

async fn health_check() -> &'static str {
    "OK"
}
