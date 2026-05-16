//! 演示使用 try_* 方法进行优雅的错误处理。
//!
//! 运行方式: `cargo run --example error_handling`

use anycms_config::{cached_config, try_get_config, try_reload_config, Config, ConfigError};
use serde::Deserialize;
use std::fs;

#[derive(Default, Deserialize, Debug)]
struct AppConfig {
    name: String,
    version: String,
    debug: bool,
}

impl Config for AppConfig {
    const PATH: &'static str = "examples/data/error_handling.toml";
}

cached_config!(AppConfig);

fn main() {
    let dir = "examples/data";
    if !std::path::Path::new(dir).exists() {
        fs::create_dir_all(dir).unwrap();
    }

    // --- 场景 1: 正常加载 ---
    fs::write(
        "examples/data/error_handling.toml",
        r#"
name = "My App"
version = "1.0.0"
debug = true
"#,
    )
    .unwrap();

    match try_get_config::<AppConfig>() {
        Ok(config) => println!("[场景1] 正常加载: name={}, debug={}", config.name, config.debug),
        Err(e) => println!("[场景1] 加载失败: {e}"),
    }

    // --- 场景 2: 文件内容损坏 ---
    fs::write("examples/data/error_handling.toml", "invalid toml {{{[").unwrap();

    // 先清除缓存（通过 reload）
    match try_reload_config::<AppConfig>() {
        Ok(config) => println!("[场景2] 意外成功: {config:?}"),
        Err(ConfigError::Parse(e)) => println!("[场景2] 解析错误（预期中）: {e}"),
        Err(e) => println!("[场景2] 其他错误: {e}"),
    }

    // --- 场景 3: reload 失败后缓存保持上一次有效值 ---
    // 文件已损坏（场景2），缓存中仍保留场景1的成功值
    match try_get_config::<AppConfig>() {
        Ok(config) => println!(
            "[场景3] 缓存仍有效（reload 失败不影响缓存）: name={}, version={}",
            config.name, config.version
        ),
        Err(e) => println!("[场景3] 加载失败: {e}"),
    }

    // --- 场景 4: 无编译默认 + 无缓存 + 文件不存在 → 回退到 Default ---
    let _ = fs::remove_file("examples/data/error_handling.toml");
    match AppConfig::try_load() {
        Ok(config) => println!(
            "[场景4] 直接 try_load（无缓存），文件不存在回退到 Default: name={:?}, version={:?}",
            config.name, config.version
        ),
        Err(e) => println!("[场景4] 加载失败: {e}"),
    }

    // --- 场景 5: 使用 load() 时错误会 panic ---
    // 以下代码在配置损坏时会 panic，适合启动阶段使用
    // AppConfig::load(); // 如果文件损坏会 panic
}
