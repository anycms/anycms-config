//! 演示环境变量覆盖配置的两种方式。
//!
//! 1. 字符串插值：配置文件中使用 `${VAR}` 和 `${VAR:default}` 占位符
//!    - 支持自动类型推断：单个 `${...}` 占位符解析后自动转为 integer / float / boolean
//!    - `"${PORT:5432}"` → integer 5432，`"${DEBUG:true}"` → boolean true
//! 2. ENV_PREFIX 前缀覆盖：通过 `APP_` 前缀的环境变量覆盖配置字段
//!
//! 运行方式:
//!   cargo run --example env_override
//!   APP_NAME=from-env DB_HOST=db.prod.com DB_PORT=3306 DB_DEBUG=true cargo run --example env_override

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
    debug: bool,
    pool_size: u32,
    timeout: f64,
}

fn main() {
    let dir = "examples/data";
    if !std::path::Path::new(dir).exists() {
        fs::create_dir_all(dir).unwrap();
    }

    // 写入包含 ${VAR} 占位符的配置文件
    // 注意：port / debug / pool_size / timeout 使用字符串形式的 ${...}
    // 解析时会自动推断为 integer / boolean / float 类型
    fs::write(
        "examples/data/env_app.toml",
        r#"
name = "my-app"
version = "1.0.0"
database_url = "postgres://${DB_USER:user}:${DB_PASS:password}@${DB_HOST:localhost}:${DB_PORT:5432}/mydb"

[database]
host = "${DB_HOST:localhost}"
port = "${DB_PORT:5432}"
debug = "${DB_DEBUG:false}"
pool_size = "${DB_POOL_SIZE:10}"
timeout = "${DB_TIMEOUT:30.5}"
"#,
    )
    .unwrap();

    // --- 场景 1: 无环境变量，使用默认值（含类型推断） ---
    unsafe {
        std::env::remove_var("DB_USER");
        std::env::remove_var("DB_PASS");
        std::env::remove_var("DB_HOST");
        std::env::remove_var("DB_PORT");
        std::env::remove_var("DB_DEBUG");
        std::env::remove_var("DB_POOL_SIZE");
        std::env::remove_var("DB_TIMEOUT");
        std::env::remove_var("APP_NAME");
        std::env::remove_var("APP_DATABASE__HOST");
    }

    let config = reload_config::<AppConfig>();
    println!("=== 场景 1: 无环境变量（使用插值默认值 + 类型推断）===");
    println!("name:             {}", config.name);
    println!("database_url:     {}", config.database_url);
    println!("database.host:    {}  (String)", config.database.host);
    println!("database.port:    {}  (u16 from \"${{DB_PORT:5432}}\")", config.database.port);
    println!("database.debug:   {}  (bool from \"${{DB_DEBUG:false}}\")", config.database.debug);
    println!("database.pool_size: {}  (u32 from \"${{DB_POOL_SIZE:10}}\")", config.database.pool_size);
    println!("database.timeout: {}  (f64 from \"${{DB_TIMEOUT:30.5}}\")", config.database.timeout);

    // --- 场景 2: 设置插值环境变量（类型推断生效） ---
    unsafe {
        std::env::set_var("DB_USER", "admin");
        std::env::set_var("DB_PASS", "s3cret");
        std::env::set_var("DB_HOST", "db.prod.com");
        std::env::set_var("DB_PORT", "3306");
        std::env::set_var("DB_DEBUG", "true");
        std::env::set_var("DB_POOL_SIZE", "20");
        std::env::set_var("DB_TIMEOUT", "60.0");
    }

    let config = reload_config::<AppConfig>();
    println!("\n=== 场景 2: 设置插值环境变量（类型推断生效）===");
    println!("database_url:     {}", config.database_url);
    println!("database.host:    {}", config.database.host);
    println!("database.port:    {}  (env DB_PORT=3306 → u16)", config.database.port);
    println!("database.debug:   {}  (env DB_DEBUG=true → bool)", config.database.debug);
    println!("database.pool_size: {}  (env DB_POOL_SIZE=20 → u32)", config.database.pool_size);
    println!("database.timeout: {}  (env DB_TIMEOUT=60.0 → f64)", config.database.timeout);

    // --- 场景 3: ENV_PREFIX 前缀覆盖 ---
    unsafe {
        std::env::set_var("APP_NAME", "from-env-override");
        std::env::set_var("APP_DATABASE__HOST", "db.env.com");
        std::env::set_var("APP_DATABASE__PORT", "3307");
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
        std::env::remove_var("DB_PORT");
        std::env::remove_var("DB_DEBUG");
        std::env::remove_var("DB_POOL_SIZE");
        std::env::remove_var("DB_TIMEOUT");
        std::env::remove_var("APP_NAME");
        std::env::remove_var("APP_DATABASE__HOST");
        std::env::remove_var("APP_DATABASE__PORT");
    }
}
