//! Demonstrates fallback to Default when config file is missing.
//!
//! Run with: `cargo run --example fallback_default`

use anycms_config::{config, get_config};
use serde::Deserialize;

#[config("examples/data/nonexistent.toml")]
#[derive(Debug, Default, Deserialize)]
struct MissingConfig {
    host: String,
    port: u16,
}

fn main() {
    // Ensure the file does NOT exist — config will fall back to Default
    let _ = std::fs::remove_file("examples/data/nonexistent.toml");

    let config = get_config::<MissingConfig>();
    println!("Config file not found, using defaults:");
    println!("Host: {:?}", config.host);
    println!("Port: {}", config.port);
}
