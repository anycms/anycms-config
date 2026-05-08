//! Demonstrates hot-reloading config via reload_config().
//!
//! Run with: `cargo run --example hot_reload`

use anycms_config::{config, get_config, reload_config};
use serde::Deserialize;
use std::fs;

#[config("examples/data/hot_reload.toml")]
#[derive(Debug, Default, Deserialize)]
struct AppSetting {
    title: String,
    debug: bool,
}

fn main() {
    let dir = "examples/data";
    if !std::path::Path::new(dir).exists() {
        fs::create_dir_all(dir).unwrap();
    }
    fs::write(
        "examples/data/hot_reload.toml",
        r#"
title = "Version 1"
debug = true
"#,
    )
    .unwrap();

    let config = get_config::<AppSetting>();
    println!("Initial:  title={}, debug={}", config.title, config.debug);

    // Simulate config file change
    fs::write(
        "examples/data/hot_reload.toml",
        r#"
title = "Version 2"
debug = false
"#,
    )
    .unwrap();

    // Cached value unchanged
    println!(
        "Cached:   title={}, debug={}",
        config.title, config.debug
    );

    // Reload from disk
    let config = reload_config::<AppSetting>();
    println!(
        "Reloaded: title={}, debug={}",
        config.title, config.debug
    );

     let config = get_config::<AppSetting>();

     println!(
        "read again: title={}, debug={}",
        config.title, config.debug
    );
}
