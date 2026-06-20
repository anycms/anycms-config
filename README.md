# anycms-config

AnyCMS 配置管理库，支持 TOML / KDL 多格式配置文件加载、深度合并、全局缓存、Profile 配置和热更新。

## 功能

- **多格式** — TOML 默认支持；KDL 经可选 `kdl` feature 启用（按文件扩展名或 `Config::FORMAT` 自动选择解析器，KDL 2.0.0）
- **编译时嵌入** — `#[config]` 宏通过 `include_str!` 在编译时嵌入配置文件内容
- **深度合并** — 运行时文件深度合并到编译时默认值上，部分覆盖不影响未覆盖字段
- **Profile 配置** — 根据 debug/release/staging 等 profile 自动加载对应配置文件
- **全局缓存** — `RwLock` 实现的线程安全单例缓存，避免重复读取文件
- **热更新** — 支持 `reload_config()` 手动刷新缓存
- **过程宏** — `#[config("path")]` 一行代码自动实现 `Config` trait

## 快速开始

### 手动实现

```rust
use anycms_config::{cached_config, get_config, Config};
use serde::Deserialize;

#[derive(Default, Deserialize)]
struct AppConfig {
    name: String,
    debug: bool,
}

impl Config for AppConfig {
    const PATH: &'static str = "config/app.toml";
}

cached_config!(AppConfig);

fn main() {
    let config = get_config::<AppConfig>();
    println!("name: {}", config.name);
}
```

### 过程宏

```rust
use anycms_config::{config, get_config};
use serde::Deserialize;

#[config("config/app.toml")]
#[derive(Debug, Default, Deserialize)]
struct AppConfig {
    name: String,
    debug: bool,
}

fn main() {
    let config = get_config::<AppConfig>();
    println!("name: {}", config.name);
}
```

### 编译时嵌入 + 运行时合并

使用 `#[config]` 宏时，配置文件会在编译时通过 `include_str!` 嵌入到二进制中。运行时行为：

- **无运行时文件** → 使用编译时嵌入的完整配置
- **部分运行时覆盖** → 深度合并，只覆盖指定字段，其余保留编译默认值
- **完整运行时覆盖** → 所有字段使用运行时值

```rust
// 编译时嵌入 config/app.toml 的内容
#[config("config/app.toml")]
#[derive(Debug, Default, Deserialize)]
struct AppConfig {
    name: String,
    version: String,
    debug: bool,
}

// 运行时 config/app.toml 只包含：
//   name = "my-app-prod"
//   debug = true
// → version 保留编译时的默认值

let config = get_config::<AppConfig>();
```

### 热更新

```rust
use anycms_config::{get_config, reload_config};

// 读取缓存
let config = get_config::<AppConfig>();

// 修改配置文件后，重新加载
let config = reload_config::<AppConfig>();
```

### Profile 配置

支持根据 profile 加载特定配置文件，自动在基础配置之后合并 profile 覆盖。

```text
文件布局：
config/
  app.toml              # 公共基础配置
  app.debug.toml        # debug 覆盖（可选）
  app.release.toml      # release 覆盖（可选）
  app.staging.toml      # 自定义 profile（可选）
```

Profile 检测优先级：

1. `RUN_PROFILE` 环境变量（支持任意值如 `staging`、`production`）
2. `cfg!(debug_assertions)` 编译时默认（`"debug"` 或 `"release"`）

```bash
# debug 模式 → 自动合并 app.toml + app.debug.toml
cargo run

# release 模式 → 自动合并 app.toml + app.release.toml
cargo run --release

# 自定义 profile → 合并 app.toml + app.staging.toml
RUN_PROFILE=staging cargo run
```

用户代码 **无需任何改动**：

```rust
// 和之前完全一样
#[config("config/app.toml")]
#[derive(Debug, Default, Deserialize)]
struct AppConfig {
    name: String,
    log_level: String,
}
```

优先级（从低到高）：`Default` → `COMPILED_DEFAULT` → 运行时基础文件 → **Profile 文件** → `${VAR}` 插值 → `ENV_PREFIX` 覆盖 → `set_override()`

### KDL 配置（可选）

除 TOML 外，还支持 [KDL](https://kdl.dev) 2.0.0。启用 `kdl` feature：

```toml
[dependencies]
anycms-config = { version = "0.9", features = ["kdl"] }
```

解析器按 `PATH` 扩展名自动选择（`.kdl` → KDL，其余 → TOML），也可用 `Config::FORMAT` 显式指定：

```rust
#[config("config/app.kdl")]   // 或对任意扩展名用 const FORMAT: Option<&'static str> = Some("kdl");
#[derive(Debug, Default, Deserialize)]
struct AppConfig {
    name: String,
    port: i64,
}
```

KDL 文档与等价 TOML（二者反序列化到同一 struct）：

```kdl
name "My App"
port 8080
database {
    host "localhost"
    port 5432
}
server host="a" port=1   // 重复同名 node 折叠为数组，对应 TOML 的 [[server]]
server host="b" port=2
```

```toml
name = "My App"
port = 8080

[database]
host = "localhost"
port = 5432

[[server]]
host = "a"
port = 1
[[server]]
host = "b"
port = 2
```

> 映射要点：嵌套块内的 `host "x"` 是子节点；node 行内的属性用 `key=value`（如 `host="a"`）。运行 `cargo run --example kdl_config --features kdl` 查看完整示例。

## API

| 函数 | 说明 |
|------|------|
| `Config::load()` | 合并编译时默认值和运行时文件，不缓存 |
| `get_config::<T>()` | 读取缓存（首次自动加载） |
| `reload_config::<T>()` | 强制重新从磁盘加载并更新缓存 |
| `detect_profile()` | 检测当前 profile（`RUN_PROFILE` > `cfg!`） |
| `profile_path(base, profile)` | 推导 profile 文件路径（`app.toml` + `debug` → `app.debug.toml`） |

## 示例

```bash
cargo run --example basic             # 手动实现 + 缓存
cargo run --example macro_usage       # 过程宏
cargo run --example compiled_default  # 编译时嵌入 + 运行时合并
cargo run --example hot_reload        # 热更新
cargo run --example profile_config    # Profile 配置（debug/release/staging）
cargo run --example fallback_default  # 无运行时文件时使用编译时默认值
cargo run --example without_cache     # 不使用缓存
cargo run --example kdl_config --features kdl  # KDL 配置加载
```

## License

MIT
