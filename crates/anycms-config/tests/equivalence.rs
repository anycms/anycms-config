//! 等价性基线测试：覆盖 TOML 高级特性与 anycms-config 高级功能。
//!
//! 目的：在引入格式无关 IR (`ConfigValue`) 重构前后，保证这些行为逐字段不变。
//!
//! 绝大多数用例采用「文件 + struct 字段断言」形式，不触碰内部 Value 类型，
//! 因此重构本身无需改动本文件。仅 `eq_set_override` / `eq_key_entry` 两处
//! 通过 `set_override` 构造值（重构时随公开 API 从 `toml::Value` 切换到
//! `serde_json::Value`，断言部分因两者 `[]` 索引与 `as_str` 语义一致而无需改）。

use anycms_config::{get_key_entry, remove_override, set_override, Config, ConfigError};
use serde::Deserialize;
use std::fs;

// ── 1. datetime（退化为 RFC3339 字符串）─────────────────────────────────

#[derive(Default, Deserialize, PartialEq, Debug)]
struct EqDatetime {
    created: String,
}

impl Config for EqDatetime {
    const PATH: &'static str = "eq_datetime.toml";
}

#[test]
fn eq_datetime_as_string() {
    let path = "eq_datetime.toml";
    fs::write(path, "created = 2024-01-15T10:30:00Z").unwrap();
    let config = EqDatetime::try_load().unwrap();
    assert_eq!(config.created, "2024-01-15T10:30:00Z");
    fs::remove_file(path).unwrap();
}

// ── 2. array ─────────────────────────────────────────────────────────

#[derive(Default, Deserialize, PartialEq, Debug)]
struct EqArray {
    #[serde(default)]
    tags: Vec<String>,
}

impl Config for EqArray {
    const PATH: &'static str = "eq_array.toml";
}

#[test]
fn eq_array_of_strings() {
    let path = "eq_array.toml";
    fs::write(path, r#"tags = ["a", "b", "c"]"#).unwrap();
    let config = EqArray::try_load().unwrap();
    assert_eq!(config.tags, vec!["a", "b", "c"]);
    fs::remove_file(path).unwrap();
}

// ── 3. array of tables ───────────────────────────────────────────────

#[derive(Default, Deserialize, PartialEq, Debug)]
struct Server {
    #[serde(default)]
    host: String,
    #[serde(default)]
    port: i64,
}

#[derive(Default, Deserialize, PartialEq, Debug)]
struct EqArrayOfTables {
    #[serde(default)]
    servers: Vec<Server>,
}

impl Config for EqArrayOfTables {
    const PATH: &'static str = "eq_aot.toml";
}

#[test]
fn eq_array_of_tables() {
    let path = "eq_aot.toml";
    fs::write(
        path,
        r#"
[[servers]]
host = "a"
port = 1

[[servers]]
host = "b"
port = 2
"#,
    )
    .unwrap();
    let config = EqArrayOfTables::try_load().unwrap();
    assert_eq!(config.servers.len(), 2);
    assert_eq!(config.servers[0].host, "a");
    assert_eq!(config.servers[0].port, 1);
    assert_eq!(config.servers[1].host, "b");
    assert_eq!(config.servers[1].port, 2);
    fs::remove_file(path).unwrap();
}

// ── 4. inline table ──────────────────────────────────────────────────

#[derive(Default, Deserialize, PartialEq, Debug)]
struct Point {
    #[serde(default)]
    x: i64,
    #[serde(default)]
    y: i64,
}

#[derive(Default, Deserialize, PartialEq, Debug)]
struct EqInline {
    #[serde(default)]
    point: Point,
}

impl Config for EqInline {
    const PATH: &'static str = "eq_inline.toml";
}

#[test]
fn eq_inline_table() {
    let path = "eq_inline.toml";
    fs::write(path, r#"point = { x = 1, y = 2 }"#).unwrap();
    let config = EqInline::try_load().unwrap();
    assert_eq!(config.point.x, 1);
    assert_eq!(config.point.y, 2);
    fs::remove_file(path).unwrap();
}

// ── 5. dotted key ────────────────────────────────────────────────────

#[derive(Default, Deserialize, PartialEq, Debug)]
struct EqDottedB {
    #[serde(default)]
    c: i64,
}

#[derive(Default, Deserialize, PartialEq, Debug)]
struct EqDottedA {
    #[serde(default)]
    b: EqDottedB,
}

#[derive(Default, Deserialize, PartialEq, Debug)]
struct EqDotted {
    #[serde(default)]
    a: EqDottedA,
}

impl Config for EqDotted {
    const PATH: &'static str = "eq_dotted.toml";
}

#[test]
fn eq_dotted_key() {
    let path = "eq_dotted.toml";
    fs::write(path, "a.b.c = 1").unwrap();
    let config = EqDotted::try_load().unwrap();
    assert_eq!(config.a.b.c, 1);
    fs::remove_file(path).unwrap();
}

// ── 6. 嵌套 table 深度合并（字段级，非整体替换）──────────────────────────

#[derive(Default, Deserialize, PartialEq, Debug)]
struct EqDb {
    #[serde(default)]
    host: String,
    #[serde(default)]
    port: i64,
}

#[derive(Default, Deserialize, PartialEq, Debug)]
struct EqDeepMerge {
    #[serde(default)]
    database: EqDb,
}

impl Config for EqDeepMerge {
    const PATH: &'static str = "eq_deep.toml";
}

#[test]
fn eq_deep_merge_nested_table() {
    let base = "eq_deep.toml";
    let profile = "eq_deep.debug.toml";
    fs::write(base, "[database]\nhost = \"h1\"\nport = 1\n").unwrap();
    fs::write(profile, "[database]\nport = 2\n").unwrap();
    // debug_assertions 模式下 detect_profile() 返回 "debug"，profile 会合并
    let config = EqDeepMerge::try_load().unwrap();
    assert_eq!(config.database.host, "h1"); // base 保留
    assert_eq!(config.database.port, 2); // profile 覆盖
    let _ = fs::remove_file(base);
    let _ = fs::remove_file(profile);
}

// ── 7. ${VAR:default} 占位符 ─────────────────────────────────────────

#[derive(Default, Deserialize, PartialEq, Debug)]
struct EqPlaceholder {
    host: String,
}

impl Config for EqPlaceholder {
    const PATH: &'static str = "eq_placeholder.toml";
}

#[test]
fn eq_placeholder_default() {
    let path = "eq_placeholder.toml";
    unsafe { std::env::remove_var("EQ_PH_HOST") };
    fs::write(path, r#"host = "${EQ_PH_HOST:localhost}""#).unwrap();
    let config = EqPlaceholder::try_load().unwrap();
    assert_eq!(config.host, "localhost");
    fs::remove_file(path).unwrap();
}

// ── 8. 占位符类型提示 |int / |float / |bool ────────────────────────────

#[derive(Default, Deserialize, PartialEq, Debug)]
struct EqHints {
    port: i64,
    debug: bool,
    timeout: f64,
}

impl Config for EqHints {
    const PATH: &'static str = "eq_hints.toml";
}

#[test]
fn eq_placeholder_type_hints() {
    let path = "eq_hints.toml";
    unsafe {
        std::env::remove_var("EQ_HINT_PORT");
        std::env::remove_var("EQ_HINT_DEBUG");
        std::env::remove_var("EQ_HINT_TIMEOUT");
    }
    fs::write(
        path,
        r#"port = "${EQ_HINT_PORT:5432|int}"
debug = "${EQ_HINT_DEBUG:false|bool}"
timeout = "${EQ_HINT_TIMEOUT:30.5|float}""#,
    )
    .unwrap();
    let config = EqHints::try_load().unwrap();
    assert_eq!(config.port, 5432);
    assert_eq!(config.debug, false);
    assert_eq!(config.timeout, 30.5);
    fs::remove_file(path).unwrap();
}

// ── 9. ENV_PREFIX 嵌套覆盖 ───────────────────────────────────────────

#[derive(Default, Deserialize, PartialEq, Debug)]
struct EqEnvDb {
    #[serde(default)]
    host: String,
}

#[derive(Default, Deserialize, PartialEq, Debug)]
struct EqEnvPrefix {
    #[serde(default)]
    name: String,
    #[serde(default)]
    database: EqEnvDb,
}

impl Config for EqEnvPrefix {
    const PATH: &'static str = "eq_envprefix.toml";
    const ENV_PREFIX: &'static str = "EQENVPREFIX_";
}

#[test]
fn eq_env_prefix_override() {
    let path = "eq_envprefix.toml";
    fs::write(path, "name = \"base\"\n[database]\nhost = \"db.local\"\n").unwrap();
    unsafe {
        std::env::set_var("EQENVPREFIX_NAME", "prod");
        std::env::set_var("EQENVPREFIX_DATABASE__HOST", "db.prod.com");
    }
    let config = EqEnvPrefix::try_load().unwrap();
    assert_eq!(config.name, "prod");
    assert_eq!(config.database.host, "db.prod.com");
    unsafe {
        std::env::remove_var("EQENVPREFIX_NAME");
        std::env::remove_var("EQENVPREFIX_DATABASE__HOST");
    }
    fs::remove_file(path).unwrap();
}

// ── 10. set_override / remove_override ───────────────────────────────
// 注：set_override 的值类型在重构后由 toml::Value 改为 ConfigValue(serde_json::Value)。

#[derive(Default, Deserialize, PartialEq, Debug)]
struct EqOverride {
    #[serde(default)]
    name: String,
    #[serde(default)]
    max: i64,
}

impl Config for EqOverride {
    const PATH: &'static str = "eq_override.toml";
    const KEY: Option<&'static str> = Some("eq_override");
}

#[test]
fn eq_set_override() {
    let path = "eq_override.toml";
    fs::write(path, "name = \"base\"\nmax = 1\n").unwrap();

    let base = EqOverride::try_load().unwrap();
    assert_eq!(base.name, "base");
    assert_eq!(base.max, 1);

    let override_value: serde_json::Value =
        serde_json::from_str(r#"{"name": "overridden", "max": 99}"#).unwrap();
    set_override("eq_override", override_value);

    let config = EqOverride::try_load().unwrap();
    assert_eq!(config.name, "overridden");
    assert_eq!(config.max, 99);

    remove_override("eq_override");
    fs::remove_file(path).unwrap();
}

// ── 11. validate ─────────────────────────────────────────────────────

#[derive(Default, Deserialize, PartialEq, Debug)]
struct EqValidate {
    #[serde(default)]
    port: i64,
}

impl Config for EqValidate {
    const PATH: &'static str = "eq_validate_err.toml";

    fn validate(&self) -> Result<(), ConfigError> {
        if self.port < 0 {
            Err(ConfigError::Validation("port must be >= 0".to_string()))
        } else {
            Ok(())
        }
    }
}

// 独立 struct，避免与 eq_validate_error_propagates 共享文件路径（多线程竞争）
#[derive(Default, Deserialize, PartialEq, Debug)]
struct EqValidateOk {
    #[serde(default)]
    port: i64,
}

impl Config for EqValidateOk {
    const PATH: &'static str = "eq_validate_ok.toml";

    fn validate(&self) -> Result<(), ConfigError> {
        if self.port < 0 {
            Err(ConfigError::Validation("port must be >= 0".to_string()))
        } else {
            Ok(())
        }
    }
}

#[test]
fn eq_validate_error_propagates() {
    let path = "eq_validate_err.toml";
    fs::write(path, "port = -1").unwrap();
    let result = EqValidate::try_load();
    assert!(result.is_err());
    match result.unwrap_err() {
        ConfigError::Validation(_) => {}
        other => panic!("Expected Validation error, got: {other:?}"),
    }
    fs::remove_file(path).unwrap();
}

#[test]
fn eq_validate_ok() {
    let path = "eq_validate_ok.toml";
    fs::write(path, "port = 80").unwrap();
    let config = EqValidateOk::try_load().unwrap();
    assert_eq!(config.port, 80);
    fs::remove_file(path).unwrap();
}

// ── 12. KeyEntry（KEY 元数据：default 与 current）──────────────────────
// set_override 值类型重构后同 #10 切换；entry.default/current 的 `[]`/as_str
// 断言在 toml::Value 与 serde_json::Value 下语义一致，无需改动。

#[derive(Default, Deserialize, PartialEq, Debug)]
struct EqKeyEntry {
    #[serde(default)]
    name: String,
}

impl Config for EqKeyEntry {
    const PATH: &'static str = "eq_keyentry.toml";
    const KEY: Option<&'static str> = Some("eq_keyentry");
}

#[test]
fn eq_key_entry_after_override() {
    let path = "eq_keyentry.toml";
    fs::write(path, "name = \"base\"").unwrap();

    let override_value: serde_json::Value =
        serde_json::from_str(r#"{"name": "changed"}"#).unwrap();
    set_override("eq_keyentry", override_value);

    let _ = EqKeyEntry::try_load().unwrap();
    let entry = get_key_entry("eq_keyentry").expect("key entry should be registered");

    assert_ne!(entry.default, entry.current);
    assert_eq!(entry.default["name"].as_str(), Some("base"));
    assert_eq!(entry.current["name"].as_str(), Some("changed"));

    remove_override("eq_keyentry");
    fs::remove_file(path).unwrap();
}
