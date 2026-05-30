use anycms_config::{Config, ConfigError};
use serde::Deserialize;
use std::fs;

// ── 原有测试（保持不变）──────────────────────────────────────────────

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

// ── Profile 测试 ─────────────────────────────────────────────────────
// 每个测试用独立的 struct + 文件路径，避免并行测试竞争文件内容。
// 只有 test_detect_profile_env_override 操作 RUN_PROFILE 环境变量，
// 其余测试依赖 cfg!(debug_assertions) 的自然 "debug" 默认值。

#[test]
fn test_profile_path_derivation() {
    assert_eq!(
        anycms_config::profile_path("config/app.toml", "debug"),
        "config/app.debug.toml"
    );
    assert_eq!(
        anycms_config::profile_path("config/app.toml", "release"),
        "config/app.release.toml"
    );
    assert_eq!(
        anycms_config::profile_path("app.toml", "staging"),
        "app.staging.toml"
    );
    // 非 .toml 扩展名
    assert_eq!(
        anycms_config::profile_path("config/app.yaml", "debug"),
        "config/app.debug.yaml"
    );
    // 无扩展名
    assert_eq!(
        anycms_config::profile_path("config/app", "debug"),
        "config/app.debug"
    );
}

#[test]
fn test_detect_profile_default() {
    // RUN_PROFILE 未设置时应返回 cfg! 对应的默认值
    let profile = anycms_config::detect_profile();
    if cfg!(debug_assertions) {
        assert_eq!(profile, "debug");
    } else {
        assert_eq!(profile, "release");
    }
}

// 独立 struct：test_profile_merge.toml
#[derive(Default, Deserialize, PartialEq, Debug)]
struct ProfileMergeConfig {
    title: String,
    #[serde(default)]
    level: String,
}

impl Config for ProfileMergeConfig {
    const PATH: &'static str = "test_profile_merge.toml";
}

#[test]
fn test_profile_merge_overrides_base() {
    let base_path = "test_profile_merge.toml";
    let profile_path = "test_profile_merge.debug.toml";

    let _ = fs::remove_file(base_path);
    let _ = fs::remove_file(profile_path);

    fs::write(base_path, r#"title = "base"
level = "info"
"#).unwrap();
    fs::write(profile_path, r#"level = "debug"
"#).unwrap();

    // debug_assertions 模式下 detect_profile() 自动返回 "debug"
    let config = ProfileMergeConfig::try_load().unwrap();
    assert_eq!(config.title, "base");       // 保留基础值
    assert_eq!(config.level, "debug");      // profile 覆盖

    let _ = fs::remove_file(base_path);
    let _ = fs::remove_file(profile_path);
}

// 独立 struct：test_profile_missing.toml
#[derive(Default, Deserialize, PartialEq, Debug)]
struct ProfileMissingConfig {
    title: String,
    #[serde(default)]
    level: String,
}

impl Config for ProfileMissingConfig {
    const PATH: &'static str = "test_profile_missing.toml";
}

#[test]
fn test_profile_missing_file_no_error() {
    let base_path = "test_profile_missing.toml";
    let _ = fs::remove_file(base_path);
    let _ = fs::remove_file("test_profile_missing.debug.toml");
    let _ = fs::remove_file("test_profile_missing.release.toml");

    // 没有任何文件 → Default
    let config = ProfileMissingConfig::try_load().unwrap();
    assert_eq!(config.title, "");
    assert_eq!(config.level, "");
}

// 独立 struct：test_profile_invalid.toml
#[derive(Default, Deserialize, PartialEq, Debug)]
struct ProfileInvalidConfig {
    title: String,
    #[serde(default)]
    level: String,
}

impl Config for ProfileInvalidConfig {
    const PATH: &'static str = "test_profile_invalid.toml";
}

#[test]
fn test_profile_invalid_toml_error() {
    let base_path = "test_profile_invalid.toml";
    let profile_path = "test_profile_invalid.debug.toml";

    fs::write(base_path, r#"title = "base"
"#).unwrap();
    fs::write(profile_path, "invalid toml {{{").unwrap();

    // debug_assertions 模式下 detect_profile() 自动返回 "debug"
    let result = ProfileInvalidConfig::try_load();
    assert!(result.is_err());
    match result.unwrap_err() {
        ConfigError::Parse(_) => {}
        other => panic!("Expected Parse error, got: {other:?}"),
    }

    let _ = fs::remove_file(base_path);
    let _ = fs::remove_file(profile_path);
}

#[test]
fn test_detect_profile_env_override() {
    // 仅测试 detect_profile() 函数本身，不涉及 Config 加载和文件 I/O。
    // env var 是进程级资源，并行测试中不能让其他测试加载到非预期的 profile 文件。

    // 1. 设置后应覆盖默认值
    unsafe { std::env::set_var("RUN_PROFILE", "staging") };
    assert_eq!(anycms_config::detect_profile(), "staging");

    // 2. 空值应回退到默认
    unsafe { std::env::set_var("RUN_PROFILE", "") };
    let profile = anycms_config::detect_profile();
    if cfg!(debug_assertions) {
        assert_eq!(profile, "debug");
    } else {
        assert_eq!(profile, "release");
    }

    unsafe { std::env::remove_var("RUN_PROFILE") };

    // 3. 自定义 profile 名称
    unsafe { std::env::set_var("RUN_PROFILE", "production") };
    assert_eq!(anycms_config::detect_profile(), "production");

    unsafe { std::env::remove_var("RUN_PROFILE") };
}
