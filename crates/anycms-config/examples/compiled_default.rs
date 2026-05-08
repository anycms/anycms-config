//! Demonstrates compile-time config embedding with runtime merge override.
//!
//! The compiled-in default config (`compiled_app.toml`) is embedded at build time.
//! At runtime:
//! - If the config file exists, its fields are **deep merged** onto the compiled defaults.
//! - If the config file is missing, the compiled defaults are used as-is.
//!
//! Run with: `cargo run --example compiled_default`

use anycms_config::{config, reload_config};
use serde::Deserialize;
use std::fs;

#[config("examples/data/compiled_app.toml")]
#[derive(Debug, Default, Deserialize)]
struct AppConfig {
    name: String,
    version: String,
    debug: bool,
    database: DatabaseConfig,
    server: ServerConfig,
}

#[derive(Debug, Default, Deserialize)]
struct DatabaseConfig {
    host: String,
    port: u16,
    name: String,
    max_connections: u32,
}

#[derive(Debug, Default, Deserialize)]
struct ServerConfig {
    host: String,
    port: u16,
}

fn print_config(label: &str, config: &AppConfig) {
    println!("\n=== {} ===", label);
    println!("name:            {}", config.name);
    println!("version:         {}", config.version);
    println!("debug:           {}", config.debug);
    println!("database.host:   {}", config.database.host);
    println!("database.port:   {}", config.database.port);
    println!("database.name:   {}", config.database.name);
    println!("database.max_conn: {}", config.database.max_connections);
    println!("server.host:     {}", config.server.host);
    println!("server.port:     {}", config.server.port);
}

fn main() {
    let config_path = "examples/data/compiled_app.toml";

    // --- Scenario 1: No runtime file → use compiled-in defaults ---
    let _ = fs::remove_file(config_path);
    // Clear cache by getting a fresh load (in real use you'd restart the app)
    let config = reload_config::<AppConfig>();
    print_config("Scenario 1: No runtime file (compiled defaults)", config);

    // --- Scenario 2: Runtime file with partial override (deep merge) ---
    // Only override some fields; the rest come from compiled defaults
    fs::write(
        config_path,
        r#"
name = "my-app-production"
debug = true

[database]
host = "db.prod.example.com"
max_connections = 50
"#,
    )
    .unwrap();

    let config = reload_config::<AppConfig>();
    print_config("Scenario 2: Runtime partial override (merged)", config);
    // Note: version, database.port, database.name, server.host, server.port
    // are all preserved from compiled defaults!

    // --- Scenario 3: Full runtime override ---
    fs::write(
        config_path,
        r#"
name = "custom-app"
version = "2.0.0"
debug = false

[database]
host = "10.0.0.1"
port = 3306
name = "custom_db"
max_connections = 100

[server]
host = "0.0.0.0"
port = 3000
"#,
    )
    .unwrap();

    let config = reload_config::<AppConfig>();
    print_config("Scenario 3: Full runtime override", config);

    // Restore original file for future compilations
    fs::write(
        config_path,
        r#"
name = "my-app"
version = "1.0.0"
debug = false

[database]
host = "localhost"
port = 5432
name = "myapp_db"
max_connections = 10

[server]
host = "127.0.0.1"
port = 8080
"#,
    )
    .unwrap();
}
