//! 演示文件监听自动热重载（需要 `watch` feature）。
//!
//! 启动后监听配置文件变更，文件修改时自动更新缓存。
//!
//! 运行方式:
//!   cargo run --example watch_reload --features watch
//!
//! 启动后，修改 examples/data/watch_reload.toml 文件内容即可观察自动重载效果。
//! 按 Ctrl+C 退出。

use anycms_config::{config, get_config, watch_config, ConfigError};
use serde::Deserialize;
use std::fs;
use std::thread;
use std::time::Duration;

#[config("examples/data/watch_reload.toml")]
#[derive(Debug, Default, Deserialize)]
struct WatchConfig {
    message: String,
}

fn main() -> Result<(), ConfigError> {
    let dir = "examples/data";
    if !std::path::Path::new(dir).exists() {
        fs::create_dir_all(dir).unwrap();
    }

    fs::write(
        "examples/data/watch_reload.toml",
        r#"
message = "Hello from watch_reload example"
"#,
    )
    .unwrap();

    // 初始加载
    let config = get_config::<WatchConfig>();
    println!("初始配置: message = {}", config.message);

    // 启动文件监听
    let _watcher = watch_config::<WatchConfig>()?;
    println!("正在监听 examples/data/watch_reload.toml 的变更...");
    println!("修改该文件后缓存会自动更新。");
    println!("按 Ctrl+C 退出。\n");

    // 模拟配置文件变更
    thread::sleep(Duration::from_millis(500));
    fs::write(
        "examples/data/watch_reload.toml",
        r#"
message = "Updated via file watch!"
"#,
    )
    .unwrap();

    // 等待文件变更事件到达
    thread::sleep(Duration::from_secs(1));

    // 检查缓存是否已更新
    let config = get_config::<WatchConfig>();
    println!("当前配置: message = {}", config.message);

    // 保持 watcher 存活，继续监听
    println!("\n_watcher 仍存活，监听继续。如需退出请按 Ctrl+C。");

    // 简单等待用户退出
    thread::sleep(Duration::from_secs(3));

    // 恢复文件
    let _ = fs::remove_file("examples/data/watch_reload.toml");

    Ok(())
}
