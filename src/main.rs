mod config;
mod dtos;
mod entities;
mod error;
mod handlers;
mod routes;
mod utils;

use std::time::Duration;

use sea_orm::{ConnectOptions, Database, DatabaseConnection};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::Config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 加载配置（需要先加载以获取日志配置）
    config::init_config();
    let conf = config::GLOBAL_CONFIG.read().unwrap();
    // 初始化日志（根据配置）
    tracing_subscriber::fmt()
        .with_env_filter(&conf.logging.level)
        .init();

    tracing::info!("Starting application...");

    // 连接数据库
    let db: DatabaseConnection = connect_database(&conf).await?;
    tracing::info!("Database connection established");

    // 创建路由
    let app: axum::Router = routes::create_routes(db);

    // 启动服务器
    let addr = format!("{}:{}", conf.server.host, conf.server.port);
    tracing::info!("Server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn connect_database(conf: &Config) -> anyhow::Result<DatabaseConnection> {
    let mut opt = ConnectOptions::new(&conf.database.url);
    opt.max_connections(100)
        .min_connections(5)
        .connect_timeout(Duration::from_secs(8))
        .acquire_timeout(Duration::from_secs(8))
        .idle_timeout(Duration::from_secs(8))
        .max_lifetime(Duration::from_secs(8))
        .sqlx_logging(true);

    let db = Database::connect(opt).await?;
    
    tracing::info!("Running database connection check...");
    
    // 测试连接
    db.ping().await?;
    
    Ok(db)
}