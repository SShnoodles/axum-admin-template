use serde::Deserialize;
use std::fs;
use once_cell::sync::Lazy;
use std::sync::RwLock;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub database: DatabaseConfig,
    pub server: ServerConfig,
    pub logging: LoggingConfig,
    pub jwt: JwtConfig,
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
}

#[derive(Debug, Deserialize, Clone)]
pub struct JwtConfig {
    pub secret_key: String,
    pub expiration_minutes: u32,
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

// Global configuration instance
pub static GLOBAL_CONFIG: Lazy<RwLock<Config>> = Lazy::new(|| {
    RwLock::new(Config {
        database: DatabaseConfig { url: String::new(), max_connections: 0, min_connections: 0, log_queries: false },
        server: ServerConfig { host: String::new(), port: 0 },
        logging: LoggingConfig { level: String::new() },
        jwt: JwtConfig { secret_key: String::new(), expiration_minutes: 0 },
    })
});

/// Initializes the global configuration
pub fn init_config() {
    let env = get_environment();
    let config_file = get_config_file(&env);

    let config_content = fs::read_to_string(&config_file).expect(format!("Failed to read config file '{}'", config_file).as_str());

    let config: Config = toml::from_str(&config_content).expect("Failed to parse config file");

    let mut gloabl = GLOBAL_CONFIG.write().unwrap();
    *gloabl = config;
}

/// Returns the current environment (development or production)
fn get_environment() -> String {
        std::env::var("APP_ENV").unwrap_or_else(|_| "development".to_string())
    }

/// Returns the config file path for the given environment
fn get_config_file(env: &str) -> String {
    match env {
        "production" | "prod" => "config.production.toml".to_string(),
        _ => "config.toml".to_string(),
    }
}