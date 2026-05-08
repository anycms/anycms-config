use anycms_config::Config;
use serde::Deserialize;
use std::fs;

#[derive(Default, Deserialize, PartialEq, Debug)]
#[allow(dead_code)]
struct TestConfig {
    title: String,
}

impl Config for TestConfig {
    const PATH: &'static str = "test_config.toml";
}

#[test]
fn test_config_loading() {
    let path = "test_config.toml";
    fs::write(path, "title = \"Test Title\"").unwrap();

    let config = TestConfig::load();
    assert_eq!(config.title, "Test Title");

    fs::remove_file(path).unwrap();
}

#[test]
fn test_config_default() {
    let _ = fs::remove_file("test_config.toml");

    let config = TestConfig::load();
    assert_eq!(config.title, "");
}

#[test]
#[should_panic(expected = "Failed to parse config")]
fn test_config_parse_error() {
    let path = "test_config.toml";
    fs::write(path, "invalid toml content").unwrap();

    TestConfig::load();
}
