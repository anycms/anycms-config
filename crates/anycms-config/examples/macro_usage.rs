//! Macro usage: use #[config(...)] attribute for automatic Config implementation.
//!
//! Run with: `cargo run --example macro_usage`

use anycms_config::{config, get_config};
use serde::Deserialize;
use std::fs;

#[config("examples/data/macro_app.toml")]
#[derive(Debug, Default, Deserialize)]
struct AppConfig {
    name: String,
    database_url: String,
    max_connections: u32,
}

#[config("examples/data/macro_logging.toml")]
#[derive(Debug, Default, Deserialize)]
struct LoggingConfig {
    level: String,
    output_file: String,
}

fn main() {
    // Ensure config files exist for the example
    let dir = "examples/data";
    if !std::path::Path::new(dir).exists() {
        fs::create_dir_all(dir).unwrap();
    }
    fs::write(
        "examples/data/macro_app.toml",
        r#"
name = "My CMS"
database_url = "mysql://localhost:3306/anycms"
max_connections = 10
"#,
    )
    .unwrap();

    fs::write(
        "examples/data/macro_logging.toml",
        r#"
level = "info"
output_file = "logs/app.log"
"#,
    )
    .unwrap();

    let app = get_config::<AppConfig>();
    let logging = get_config::<LoggingConfig>();

    println!("=== App Config ===");
    println!("Name: {}", app.name);
    println!("Database URL: {}", app.database_url);
    println!("Max Connections: {}", app.max_connections);

    println!("\n=== Logging Config ===");
    println!("Level: {}", logging.level);
    println!("Output File: {}", logging.output_file);
}
