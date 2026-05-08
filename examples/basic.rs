//! Basic usage: manually implement Config trait and use cached access.
//!
//! Run with: `cargo run --example basic`

use anycms_config::{cached_config, get_config, Config};
use serde::Deserialize;
use std::fs;

#[derive(Default, Deserialize, Debug)]
struct AppConfig {
    name: String,
    version: String,
    debug: bool,
}

impl Config for AppConfig {
    const PATH: &'static str = "examples/data/basic.toml";
}

cached_config!(AppConfig);

fn main() {
    // Ensure the config file exists for the example
    let dir = "examples/data";
    if !std::path::Path::new(dir).exists() {
        fs::create_dir_all(dir).unwrap();
    }
    fs::write(
        "examples/data/basic.toml",
        r#"
name = "My App"
version = "1.0.0"
debug = true
"#,
    )
    .unwrap();

    let config = get_config::<AppConfig>();
    println!("App Name: {}", config.name);
    println!("Version: {}", config.version);
    println!("Debug: {}", config.debug);
}
