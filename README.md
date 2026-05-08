# anycms-config

AnyCMS 配置管理库，支持 TOML 配置文件加载、全局缓存和热更新。

## 功能

- **编译时嵌入** — `#[config]` 宏通过 `include_str!` 在编译时嵌入配置文件内容
- **深度合并** — 运行时文件深度合并到编译时默认值上，部分覆盖不影响未覆盖字段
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

## API

| 函数 | 说明 |
|------|------|
| `Config::load()` | 合并编译时默认值和运行时文件，不缓存 |
| `get_config::<T>()` | 读取缓存（首次自动加载） |
| `reload_config::<T>()` | 强制重新从磁盘加载并更新缓存 |

## 示例

```bash
cargo run --example basic             # 手动实现 + 缓存
cargo run --example macro_usage       # 过程宏
cargo run --example compiled_default  # 编译时嵌入 + 运行时合并
cargo run --example hot_reload        # 热更新
cargo run --example fallback_default  # 无运行时文件时使用编译时默认值
cargo run --example without_cache     # 不使用缓存
```

## License

MIT
