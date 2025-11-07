use serde::Deserialize;
use std::fs;
use anyhow::{Context, Result};

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub database: DatabaseConfig,
    pub server: ServerConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub url: String,
    #[serde(default = "default_max_connections")]
    pub max_connections: u32,
    #[serde(default = "default_min_connections")]
    pub min_connections: u32,
    #[serde(default = "default_log_queries")]
    pub log_queries: bool,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Deserialize, Clone)]
pub struct LoggingConfig {
    #[serde(default = "default_log_level")]
    pub level: String,
    #[serde(default = "default_log_format")]
    pub format: String,
}

fn default_max_connections() -> u32 {
    5
}

fn default_min_connections() -> u32 {
    1
}

fn default_log_queries() -> bool {
    false
}

fn default_log_level() -> String {
    "info".to_string()
}

fn default_log_format() -> String {
    "pretty".to_string()
}

impl Config {
    pub fn new() -> Result<Self> {
        let env = Self::get_environment();
        let config_file = Self::get_config_file(&env);

        let config_content = fs::read_to_string(&config_file)
            .with_context(|| format!("Failed to read config file '{}'", config_file))?;

        let config: Config = toml::from_str(&config_content)
            .context("Failed to parse config file")?;

        Ok(config)
    }

    /// 获取当前环境（development 或 production）
    fn get_environment() -> String {
        std::env::var("APP_ENV").unwrap_or_else(|_| "development".to_string())
    }

    /// 根据环境获取配置文件路径
    fn get_config_file(env: &str) -> String {
        match env {
            "production" | "prod" => "config.production.toml".to_string(),
            _ => "config.toml".to_string(),
        }
    }

    pub fn database_url(&self) -> &str {
        &self.database.url
    }

    pub fn server_addr(&self) -> String {
        format!("{}:{}", self.server.host, self.server.port)
    }

    pub fn is_production(&self) -> bool {
        Self::get_environment() == "production" || Self::get_environment() == "prod"
    }

    pub fn print_info(&self) {
        let env = Self::get_environment();
        println!("========================================");
        println!("  Environment: {}", env);
        println!("  Database: {}", Self::mask_database_url(&self.database.url));
        println!("  Server: {}", self.server_addr());
        println!("  Log Level: {}", self.logging.level);
        println!("  Log Format: {}", self.logging.format);
        println!("========================================");
    }

    /// 隐藏数据库密码（用于日志输出）
    fn mask_database_url(url: &str) -> String {
        if let Some(pos) = url.find("://") {
            if let Some(at_pos) = url[pos + 3..].find('@') {
                let scheme = &url[..pos + 3];
                let after_at = &url[pos + 3 + at_pos..];
                return format!("{}***{}", scheme, after_at);
            }
        }
        "***".to_string()
    }
}