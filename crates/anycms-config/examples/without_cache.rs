//! Demonstrates loading config without caching (reads file every time).
//!
//! Run with: `cargo run --example without_cache`

use anycms_config::Config;
use serde::Deserialize;
use std::fs;

#[derive(Default, Deserialize, Debug)]
struct ServerConfig {
    host: String,
    port: u16,
}

impl Config for ServerConfig {
    const PATH: &'static str = "examples/data/server.toml";
}

fn main() {
    let dir = "examples/data";
    if !std::path::Path::new(dir).exists() {
        fs::create_dir_all(dir).unwrap();
    }
    fs::write(
        "examples/data/server.toml",
        r#"
host = "127.0.0.1"
port = 8080
"#,
    )
    .unwrap();

    // Each load() call reads from disk
    let config1 = ServerConfig::load();
    println!("First load: {}:{}", config1.host, config1.port);

    // Modify the file
    fs::write(
        "examples/data/server.toml",
        r#"
host = "0.0.0.0"
port = 3000
"#,
    )
    .unwrap();

    let config2 = ServerConfig::load();
    println!("Second load (file changed): {}:{}", config2.host, config2.port);
}
