//! 演示环境变量覆盖配置的两种方式。
//!
//! 1. 字符串插值：配置文件中使用 `${VAR}` 和 `${VAR:default}` 占位符
//! 2. ENV_PREFIX 前缀覆盖：通过 `APP_` 前缀的环境变量覆盖配置字段
//!
//! 运行方式:
//!   cargo run --example env_override
//!   APP_NAME=from-env APP_DATABASE__HOST=db.env.com DB_USER=admin DB_PASS=secret cargo run --example env_override

use anycms_config::{config, reload_config};
use serde::Deserialize;
use std::fs;

#[config("examples/data/env_app.toml", env_prefix = "APP_")]
#[derive(Debug, Default, Deserialize)]
struct AppConfig {
    name: String,
    version: String,
    database_url: String,
    #[allow(dead_code)]
    database: DatabaseConfig,
}

#[derive(Debug, Default, Deserialize)]
struct DatabaseConfig {
    host: String,
    port: u16,
}

fn main() {
    let dir = "examples/data";
    if !std::path::Path::new(dir).exists() {
        fs::create_dir_all(dir).unwrap();
    }

    // 写入包含 ${VAR} 占位符的配置文件
    fs::write(
        "examples/data/env_app.toml",
        r#"
name = "my-app"
version = "1.0.0"
database_url = "postgres://${DB_USER:user}:${DB_PASS:password}@${DB_HOST:localhost}:5432/mydb"

[database]
host = "localhost"
port = 5432
"#,
    )
    .unwrap();

    // --- 场景 1: 无环境变量，使用默认值 ---
    unsafe {
        std::env::remove_var("DB_USER");
        std::env::remove_var("DB_PASS");
        std::env::remove_var("DB_HOST");
        std::env::remove_var("APP_NAME");
        std::env::remove_var("APP_DATABASE__HOST");
    }

    let config = reload_config::<AppConfig>();
    println!("=== 场景 1: 无环境变量（使用插值默认值）===");
    println!("name:          {}", config.name);
    println!("database_url:  {}", config.database_url);
    println!("database.host: {}", config.database.host);

    // --- 场景 2: 设置插值环境变量 ---
    unsafe {
        std::env::set_var("DB_USER", "admin");
        std::env::set_var("DB_PASS", "s3cret");
        std::env::set_var("DB_HOST", "db.prod.com");
    }

    let config = reload_config::<AppConfig>();
    println!("\n=== 场景 2: 设置插值环境变量 ===");
    println!("database_url:  {}", config.database_url);

    // --- 场景 3: ENV_PREFIX 前缀覆盖 ---
    unsafe {
        std::env::set_var("APP_NAME", "from-env-override");
        std::env::set_var("APP_DATABASE__HOST", "db.env.com");
        std::env::set_var("APP_DATABASE__PORT", "3306");
    }

    let config = reload_config::<AppConfig>();
    println!("\n=== 场景 3: ENV_PREFIX 前缀覆盖 ===");
    println!("name:          {} (被 APP_NAME 覆盖)", config.name);
    println!(
        "database.host: {} (被 APP_DATABASE__HOST 覆盖)",
        config.database.host
    );
    println!(
        "database.port: {} (被 APP_DATABASE__PORT 覆盖)",
        config.database.port
    );

    // 清理
    unsafe {
        std::env::remove_var("DB_USER");
        std::env::remove_var("DB_PASS");
        std::env::remove_var("DB_HOST");
        std::env::remove_var("APP_NAME");
        std::env::remove_var("APP_DATABASE__HOST");
        std::env::remove_var("APP_DATABASE__PORT");
    }
}
