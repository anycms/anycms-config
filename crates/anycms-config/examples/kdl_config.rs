//! KDL 配置加载示例（需 `--features kdl`）。
//!
//! Run with: `cargo run --example kdl_config --features kdl`
//!
//! 展示 `#[config("...app.kdl")]` 通过扩展名自动选择 KDL 解析器，
//! 享受与 TOML 一致的深度合并、缓存等能力。

use anycms_config::config;
use serde::Deserialize;

#[config("examples/data/app.kdl")]
#[derive(Debug, Default, Deserialize)]
struct AppConfig {
    #[serde(default)]
    name: String,
    #[serde(default)]
    port: i64,
    #[serde(default)]
    database: Db,
}

#[derive(Debug, Default, Deserialize)]
struct Db {
    #[serde(default)]
    host: String,
    #[serde(default)]
    port: i64,
}

fn main() {
    let config = anycms_config::get_config::<AppConfig>();
    println!("name:     {}", config.name);
    println!("port:     {}", config.port);
    println!(
        "database: {}@{}",
        config.database.port, config.database.host
    );
}
