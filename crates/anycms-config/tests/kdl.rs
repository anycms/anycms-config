//! KDL 配置加载测试（需 `--features kdl`）。
//!
//! 验证 KDL 文档与等价 TOML 反序列化到同一 struct，覆盖标量、布尔、嵌套对象、
//! 以及通过「重复同名 node」表达的数组（对齐 TOML 的 `[[array of tables]]`）。
//! 另验证 `#[config("..kdl")]` 的编译时内嵌默认（COMPILED_DEFAULT）能按 KDL 解析。

#![cfg(feature = "kdl")]

use anycms_config::{config, Config};
use serde::Deserialize;
use std::fs;

#[derive(Default, Deserialize, PartialEq, Debug)]
struct Db {
    #[serde(default)]
    host: String,
    #[serde(default)]
    port: i64,
}

#[derive(Default, Deserialize, PartialEq, Debug)]
struct Server {
    #[serde(default)]
    host: String,
    #[serde(default)]
    port: i64,
}

// 用宏生成两个字段相同的 struct，分别绑定 .kdl 与 .toml 路径，
// 从而在测试中直接对比两格式加载结果。
macro_rules! app_struct {
    ($name:ident) => {
        #[derive(Default, Deserialize, PartialEq, Debug)]
        struct $name {
            #[serde(default)]
            name: String,
            #[serde(default)]
            max_connections: i64,
            #[serde(default)]
            debug: bool,
            #[serde(default)]
            database: Db,
            #[serde(default)]
            server: Vec<Server>,
        }
    };
}

app_struct!(KdlApp);
app_struct!(TomlApp);

impl Config for KdlApp {
    const PATH: &'static str = "kdl_eq_app.kdl";
}

impl Config for TomlApp {
    const PATH: &'static str = "kdl_eq_app.toml";
}

const KDL_TEXT: &str = r#"name "My CMS"
max_connections 10
debug true
database {
    host "localhost"
    port 5432
}
server host="a" port=1
server host="b" port=2
"#;

const TOML_TEXT: &str = r#"name = "My CMS"
max_connections = 10
debug = true

[database]
host = "localhost"
port = 5432

[[server]]
host = "a"
port = 1

[[server]]
host = "b"
port = 2
"#;

#[test]
fn kdl_equivalent_to_toml() {
    fs::write("kdl_eq_app.kdl", KDL_TEXT).unwrap();
    fs::write("kdl_eq_app.toml", TOML_TEXT).unwrap();

    let k = KdlApp::try_load().unwrap();
    let t = TomlApp::try_load().unwrap();

    assert_eq!(k.name, t.name);
    assert_eq!(k.name, "My CMS");
    assert_eq!(k.max_connections, t.max_connections);
    assert_eq!(k.max_connections, 10);
    assert_eq!(k.debug, t.debug);
    assert_eq!(k.debug, true);
    assert_eq!(k.database, t.database);
    assert_eq!(k.database.host, "localhost");
    assert_eq!(k.database.port, 5432);
    assert_eq!(k.server, t.server);
    assert_eq!(k.server.len(), 2);
    assert_eq!(k.server[0].host, "a");
    assert_eq!(k.server[1].port, 2);

    fs::remove_file("kdl_eq_app.kdl").unwrap();
    fs::remove_file("kdl_eq_app.toml").unwrap();
}

// 验证 .kdl 路径的编译时内嵌默认（COMPILED_DEFAULT）按 KDL 解析。
// 宏用 include_str! 嵌入原文，运行时 detect_format 按 .kdl 扩展名选择 KDL 解析器。
#[config("examples/data/kdl_compiled.kdl")]
#[derive(Debug, Default, Deserialize)]
struct CompiledKdl {
    #[serde(default)]
    name: String,
    #[serde(default)]
    port: i64,
    #[serde(default)]
    debug: bool,
}

#[test]
fn kdl_compiled_default() {
    // 运行时同路径文件存在，但 COMPILED_DEFAULT 已嵌入等价 KDL，结果一致
    let c = CompiledKdl::try_load().unwrap();
    assert_eq!(c.name, "Compiled KDL");
    assert_eq!(c.port, 8080);
    assert_eq!(c.debug, false);
}

// ── KDL 边界用例 ─────────────────────────────────────────────────────

// Null property：node 的 property 值为 null 时该键被省略
#[derive(Default, Deserialize, PartialEq, Debug)]
struct NullOuter {
    #[serde(default)]
    config: NullInner,
}

#[derive(Default, Deserialize, PartialEq, Debug)]
struct NullInner {
    #[serde(default)]
    host: String,
    #[serde(default)]
    port: i64,
}

impl Config for NullOuter {
    const PATH: &'static str = "kdl_null_props.kdl";
}

#[test]
fn kdl_null_property_is_omitted() {
    // config node 的 port property 为 null → 被跳过，config.port 保持 default
    fs::write("kdl_null_props.kdl", "config host=\"h\" port=null\n").unwrap();
    let c = NullOuter::try_load().unwrap();
    assert_eq!(c.config.host, "h");
    assert_eq!(c.config.port, 0); // null property 被省略 → default
    fs::remove_file("kdl_null_props.kdl").unwrap();
}

// 显式 FORMAT 覆盖：用非 .kdl 扩展名 + const FORMAT 强制按 KDL 解析
#[derive(Default, Deserialize, PartialEq, Debug)]
struct FormatOverride {
    #[serde(default)]
    name: String,
}

impl Config for FormatOverride {
    // 故意用 .cfg 扩展名（detect_format 默认认为是 TOML），用 FORMAT 强制 KDL
    const PATH: &'static str = "kdl_format_override.cfg";
    const FORMAT: Option<&'static str> = Some("kdl");
}

#[test]
fn kdl_format_override_parses_as_kdl() {
    fs::write("kdl_format_override.cfg", "name \"via-format-override\"\n").unwrap();
    let c = FormatOverride::try_load().unwrap();
    assert_eq!(c.name, "via-format-override");
    fs::remove_file("kdl_format_override.cfg").unwrap();
}

// _args 保留键：node 多个位置参数折叠为数组
#[derive(Default, Deserialize, PartialEq, Debug)]
struct ArgsNode {
    #[serde(default)]
    command: ArgsFields,
}

#[derive(Default, Deserialize, PartialEq, Debug)]
struct ArgsFields {
    #[serde(default)]
    _args: serde_json::Value,
}

impl Config for ArgsNode {
    const PATH: &'static str = "kdl_args.kdl";
}

#[test]
fn kdl_positional_args_collected_under_args() {
    // command 有两个位置参数 → 折叠为 _args 数组
    fs::write("kdl_args.kdl", "command \"run\" \"--verbose\"\n").unwrap();
    let c = ArgsNode::try_load().unwrap();
    assert_eq!(c.command._args, serde_json::json!(["run", "--verbose"]));
    fs::remove_file("kdl_args.kdl").unwrap();
}
