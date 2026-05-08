//! Demonstrates fallback to compiled-in default when runtime file is missing.
//!
//! The compiled default has `host = "compiled-default-host"` and `port = 3000`.
//! Since we delete the runtime file, those compiled defaults are used.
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
    // Ensure the file does NOT exist — config will use compiled-in defaults
    let _ = std::fs::remove_file("examples/data/nonexistent.toml");

    let config = get_config::<MissingConfig>();
    println!("Runtime file missing, using compiled-in defaults:");
    println!("Host: {:?}", config.host);
    println!("Port: {}", config.port);

    // Restore file for future compilations
    std::fs::write(
        "examples/data/nonexistent.toml",
        r#"host = "compiled-default-host"
port = 3000
"#,
    )
    .unwrap();
}
