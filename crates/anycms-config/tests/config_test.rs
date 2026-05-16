use anycms_config::{Config, ConfigError};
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
#[should_panic(expected = "Failed to load config")]
fn test_config_parse_error() {
    let path = "test_config.toml";
    fs::write(path, "invalid toml content").unwrap();

    TestConfig::load();
}

#[test]
fn test_try_load_success() {
    let path = "test_config.toml";
    fs::write(path, "title = \"Hello\"").unwrap();

    let config = TestConfig::try_load().unwrap();
    assert_eq!(config.title, "Hello");

    fs::remove_file(path).unwrap();
}

#[test]
fn test_try_load_missing_file_falls_back_to_default() {
    let _ = fs::remove_file("test_config.toml");

    let config = TestConfig::try_load().unwrap();
    assert_eq!(config.title, "");
}

#[test]
fn test_try_load_parse_error() {
    let path = "test_config.toml";
    fs::write(path, "invalid toml {{[").unwrap();

    let result = TestConfig::try_load();
    assert!(result.is_err());
    match result.unwrap_err() {
        ConfigError::Parse(_) => {}
        other => panic!("Expected Parse error, got: {other:?}"),
    }

    fs::remove_file(path).unwrap();
}
