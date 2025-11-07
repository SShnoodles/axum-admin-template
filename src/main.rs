mod config;
mod dtos;
mod entities;
mod error;
mod handlers;
mod routes;
mod utils;

use sea_orm::{Database, DatabaseConnection};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 加载配置（需要先加载以获取日志配置）
    let config = config::Config::new()?;

    // 初始化日志（根据配置）
    let log_level = config.logging.level.as_str();
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| format!("axum_admin_template={},tower_http=debug", log_level).into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting application...");

    // 连接数据库
    let db: DatabaseConnection = connect_database(&config).await?;
    tracing::info!("Database connection established");

    // 创建路由
    let app: axum::Router = routes::create_routes(db);

    // 启动服务器
    let addr = config.server_addr();
    tracing::info!("Server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn connect_database(config: &config::Config) -> anyhow::Result<DatabaseConnection> {
    let db = Database::connect(config.database_url()).await?;
    
    tracing::info!("Running database connection check...");
    
    // 测试连接
    db.ping().await?;
    
    Ok(db)
}