//! Demonstrates profile-based configuration loading.
//!
//! Base config is loaded from `profile_app.toml`, then profile-specific
//! values from `profile_app.debug.toml` or `profile_app.release.toml`
//! are deep-merged on top.
//!
//! Run with:
//!   cargo run --example profile_config
//!   RUN_PROFILE=release cargo run --example profile_config
//!   RUN_PROFILE=staging cargo run --example profile_config

use anycms_config::{config, detect_profile, get_config, profile_path};
use serde::Deserialize;
use std::fs;

#[config("examples/data/profile_app.toml")]
#[derive(Debug, Default, Deserialize)]
struct AppConfig {
    name: String,
    debug: bool,
    log_level: String,
    #[serde(default)]
    database: DatabaseConfig,
}

#[derive(Debug, Default, Deserialize)]
struct DatabaseConfig {
    #[serde(default = "default_db_host")]
    host: String,
    #[serde(default = "default_db_port")]
    port: u16,
    #[serde(default = "default_max_conn")]
    max_connections: u32,
}

fn default_db_host() -> String {
    "localhost".to_string()
}
fn default_db_port() -> u16 {
    5432
}
fn default_max_conn() -> u32 {
    10
}

fn main() {
    // Initialize tracing subscriber to show config loading logs
    tracing_subscriber::fmt()
        .with_target(false)
        .with_level(true)
        .init();

    let dir = "examples/data";
    if !std::path::Path::new(dir).exists() {
        fs::create_dir_all(dir).unwrap();
    }

    // Write base config (common defaults)
    fs::write(
        "examples/data/profile_app.toml",
        r#"
name = "my-app"
debug = false
log_level = "info"

[database]
host = "localhost"
port = 5432
max_connections = 10
"#,
    )
    .unwrap();

    // Write debug profile (development overrides)
    fs::write(
        "examples/data/profile_app.debug.toml",
        r#"
debug = true
log_level = "debug"

[database]
max_connections = 2
"#,
    )
    .unwrap();

    // Write release profile (production overrides)
    fs::write(
        "examples/data/profile_app.release.toml",
        r#"
log_level = "warn"

[database]
host = "db.prod.example.com"
max_connections = 100
"#,
    )
    .unwrap();

    // Show active profile info
    let profile = detect_profile();
    let profile_file = profile_path("examples/data/profile_app.toml", &profile);
    println!("Active profile:  {}", profile);
    println!("Profile file:    {}", profile_file);

    // Load config — profile file is automatically merged
    let config = get_config::<AppConfig>();
    println!("\nLoaded config:");
    println!("  name:           {}", config.name);
    println!("  debug:          {}", config.debug);
    println!("  log_level:      {}", config.log_level);
    println!("  database.host:  {}", config.database.host);
    println!("  database.port:  {}", config.database.port);
    println!("  database.max_conn: {}", config.database.max_connections);

    // Cleanup
    let _ = fs::remove_file("examples/data/profile_app.toml");
    let _ = fs::remove_file("examples/data/profile_app.debug.toml");
    let _ = fs::remove_file("examples/data/profile_app.release.toml");
}
