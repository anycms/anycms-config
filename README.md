# anycms-config

AnyCMS 配置管理库，支持 TOML 配置文件加载、全局缓存和热更新。

## 功能

- **配置加载** — 从 TOML 文件加载配置，文件不存在时自动 fallback 到 `Default`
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
| `Config::load()` | 每次从磁盘读取，不缓存 |
| `get_config::<T>()` | 读取缓存（首次自动加载） |
| `reload_config::<T>()` | 强制重新从磁盘加载并更新缓存 |

## 示例

```bash
cargo run --example basic             # 手动实现 + 缓存
cargo run --example macro_usage       # 过程宏
cargo run --example hot_reload        # 热更新
cargo run --example fallback_default  # 文件不存在时 fallback
cargo run --example without_cache     # 不使用缓存
```

## License

MIT
