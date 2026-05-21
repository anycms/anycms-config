//! Key-based override: dynamically override config values at runtime.
//!
//! Run with: `cargo run --example key_override`
//!
//! Demonstrates:
//! - #[config(..., key = "app")] enables dynamic override
//! - set_override() registers a TOML value before loading
//! - registered_keys() / get_key_entry() query metadata

use anycms_config::{config, get_config, get_key_entry, registered_keys, set_override};
use serde::Deserialize;

#[config("examples/data/override_app.toml", key = "app")]
#[derive(Debug, Default, Deserialize)]
struct AppConfig {
    name: String,
    database_url: String,
    max_connections: u32,
}

fn main() {
    // --- Before override ---
    println!("=== 1. Original config (no override) ===");
    // Load once to see the defaults, then clear cache so we can reload with override
    let original = get_config::<AppConfig>();
    println!("name:            {}", original.name);
    println!("database_url:    {}", original.database_url);
    println!("max_connections: {}", original.max_connections);

    // Check registered keys
    let keys = registered_keys();
    println!("\nregistered keys: {:?}", keys);

    if let Some(entry) = get_key_entry("app") {
        println!("type_name:       {}", entry.type_name);
        println!("default (toml):  {}", entry.default);
        println!("current (toml):  {}", entry.current);
    }

    // --- Apply override (simulating DB-loaded config) ---
    println!("\n=== 2. Override from \"database\" ===");
    let db_override = r#"name = "My CMS (Production)"
max_connections = 100"#;
    let override_value: toml::Value = toml::from_str(db_override).unwrap();
    println!("override value:  {}", override_value);

    set_override("app", override_value);

    // Reload to apply override
    let reloaded = anycms_config::reload_config::<AppConfig>();
    println!("\nname:            {}", reloaded.name);
    println!("database_url:    {}", reloaded.database_url);
    println!("max_connections: {}", reloaded.max_connections);

    // Check metadata after override
    if let Some(entry) = get_key_entry("app") {
        println!("\ndefault (toml):  {}", entry.default);
        println!("current (toml):  {}", entry.current);
    }

    // --- Diff: which fields were overridden ---
    println!("\n=== 3. Diff: overridden fields ===");
    if let Some(entry) = get_key_entry("app") {
        show_diff(&entry.default, &entry.current);
    }
}

fn show_diff(default: &toml::Value, current: &toml::Value) {
    match (default, current) {
        (toml::Value::Table(d), toml::Value::Table(c)) => {
            for (key, c_val) in c {
                if let Some(d_val) = d.get(key) {
                    if d_val != c_val {
                        println!("  {} : {} -> {}", key, d_val, c_val);
                    }
                } else {
                    println!("  {} : (new) -> {}", key, c_val);
                }
            }
        }
        _ => {
            if default != current {
                println!("  {} -> {}", default, current);
            }
        }
    }
}
