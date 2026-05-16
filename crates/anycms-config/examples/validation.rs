//! 演示配置校验功能。
//!
//! 通过实现 `Config::validate()` 方法，在加载后自动执行校验。
//!
//! 运行方式: `cargo run --example validation`

use anycms_config::{cached_config, try_reload_config, Config, ConfigError};
use serde::Deserialize;
use std::fs;

#[derive(Default, Deserialize, Debug, PartialEq)]
struct ServerConfig {
    host: String,
    port: u16,
}

impl Config for ServerConfig {
    const PATH: &'static str = "examples/data/validation.toml";

    fn validate(&self) -> Result<(), ConfigError> {
        if self.port == 0 {
            return Err(ConfigError::Validation("port cannot be 0".into()));
        }
        if self.host.is_empty() {
            return Err(ConfigError::Validation("host cannot be empty".into()));
        }
        Ok(())
    }
}

cached_config!(ServerConfig);

fn main() {
    let dir = "examples/data";
    if !std::path::Path::new(dir).exists() {
        fs::create_dir_all(dir).unwrap();
    }

    // --- 场景 1: 有效配置 ---
    fs::write(
        "examples/data/validation.toml",
        r#"
host = "127.0.0.1"
port = 8080
"#,
    )
    .unwrap();

    match ServerConfig::try_load() {
        Ok(config) => println!("[场景1] 有效配置: host={}, port={}", config.host, config.port),
        Err(e) => println!("[场景1] 意外错误: {e}"),
    }

    // --- 场景 2: port 为 0，校验失败 ---
    fs::write(
        "examples/data/validation.toml",
        r#"
host = "127.0.0.1"
port = 0
"#,
    )
    .unwrap();

    match try_reload_config::<ServerConfig>() {
        Ok(_) => println!("[场景2] 意外成功"),
        Err(ConfigError::Validation(msg)) => {
            println!("[场景2] 校验失败（预期中）: {msg}")
        }
        Err(e) => println!("[场景2] 其他错误: {e}"),
    }

    // --- 场景 3: host 为空，校验失败 ---
    fs::write(
        "examples/data/validation.toml",
        r#"
host = ""
port = 3000
"#,
    )
    .unwrap();

    match try_reload_config::<ServerConfig>() {
        Ok(_) => println!("[场景3] 意外成功"),
        Err(ConfigError::Validation(msg)) => {
            println!("[场景3] 校验失败（预期中）: {msg}")
        }
        Err(e) => println!("[场景3] 其他错误: {e}"),
    }

    // 清理
    let _ = fs::remove_file("examples/data/validation.toml");
}
