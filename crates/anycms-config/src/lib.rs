//! 配置管理模块，支持编译时内嵌、深度合并、全局缓存和热重载。
//!
//! # 错误处理
//!
//! 所有加载操作提供两组 API：
//! - `try_load()` / `try_get()` / `try_reload()` — 返回 `Result`，适合需要优雅降级的场景
//! - `load()` / `get()` / `reload()` — 失败时 panic，适合启动阶段配置不可缺的场景
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::fs;
use std::sync::{OnceLock, RwLock};

use serde::de::DeserializeOwned;

fn registry() -> &'static RwLock<HashMap<TypeId, &'static (dyn Any + Send + Sync)>> {
    static REGISTRY: OnceLock<RwLock<HashMap<TypeId, &'static (dyn Any + Send + Sync)>>> =
        OnceLock::new();
    REGISTRY.get_or_init(|| RwLock::new(HashMap::new()))
}

/// 深度合并 TOML 值：override 中的字段覆盖 base，缺失字段保留 base 的值
fn merge_toml(base: &mut toml::Value, override_val: &toml::Value) {
    match (base, override_val) {
        (toml::Value::Table(base_table), toml::Value::Table(override_table)) => {
            for (key, value) in override_table {
                match base_table.get_mut(key) {
                    Some(base_value) => merge_toml(base_value, value),
                    None => {
                        base_table.insert(key.clone(), value.clone());
                    }
                }
            }
        }
        (base, override_val) => *base = override_val.clone(),
    }
}

/// 配置加载过程中可能发生的错误。
#[derive(Debug)]
pub enum ConfigError {
    /// 读取配置文件时发生 I/O 错误（文件不存在以外的错误）
    Io(std::io::Error),
    /// TOML 解析或反序列化失败
    Parse(toml::de::Error),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::Io(err) => write!(f, "IO error: {err}"),
            ConfigError::Parse(err) => write!(f, "TOML parse error: {err}"),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConfigError::Io(err) => Some(err),
            ConfigError::Parse(err) => Some(err),
        }
    }
}

/// 配置 trait，定义配置加载行为。
///
/// 实现此 trait 的类型可以通过 `load()` 或 `try_load()` 加载配置，
/// 以编译时内嵌的默认配置为基础，运行时文件深度合并覆盖。
pub trait Config: Default + DeserializeOwned {
    /// 配置文件的路径
    const PATH: &'static str;

    /// 编译时内嵌的默认配置内容（通过 include_str! 嵌入）
    const COMPILED_DEFAULT: &'static str = "";

    /// 尝试加载配置，返回 `Result`。
    ///
    /// 加载逻辑：
    /// 1. 既无编译时默认也无运行时文件 → 返回 `Default`
    /// 2. 有编译时默认 → 作为基础
    /// 3. 运行时文件存在 → 深度合并到基础配置上
    fn try_load() -> Result<Self, ConfigError> {
        let has_compiled = !Self::COMPILED_DEFAULT.is_empty();
        let runtime_result = fs::read_to_string(Self::PATH);

        // 既无编译时默认，运行时文件也不存在 → Default
        if !has_compiled {
            match &runtime_result {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
                Err(e) => return Err(ConfigError::Io(std::io::Error::new(e.kind(), e.to_string()))),
                _ => {}
            }
        }

        // 解析编译时默认作为基础
        let mut base: toml::Value = if has_compiled {
            toml::from_str(Self::COMPILED_DEFAULT).map_err(ConfigError::Parse)?
        } else {
            toml::Value::Table(toml::map::Map::new())
        };

        // 运行时文件深度合并到基础配置上
        match runtime_result {
            Ok(content) => {
                let runtime: toml::Value = toml::from_str(&content).map_err(ConfigError::Parse)?;
                merge_toml(&mut base, &runtime);
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(ConfigError::Io(e)),
        }

        base.try_into().map_err(ConfigError::Parse)
    }

    /// 加载配置，失败时 panic。
    ///
    /// 适用于启动阶段配置不可缺失的场景。需要优雅处理错误时，请使用 `try_load()`。
    fn load() -> Self {
        Self::try_load().unwrap_or_else(|e| {
            panic!(
                "Failed to load config for {}: {e}",
                std::any::type_name::<Self>()
            )
        })
    }
}

/// 带缓存的配置 trait。
///
/// 提供全局线程安全的配置缓存，首次访问时自动加载，支持热重载。
/// 所有 `try_*` 方法返回 `Result`，对应的非 `try_` 方法在失败时 panic。
pub trait CachedConfig: Config + Sized + Send + Sync + 'static {
    /// 尝试获取缓存实例，首次访问时自动加载。
    fn try_get() -> Result<&'static Self, ConfigError> {
        let key = TypeId::of::<Self>();
        {
            let reg = registry().read().unwrap();
            if let Some(cached) = reg.get(&key) {
                return Ok(cached.downcast_ref::<Self>().unwrap());
            }
        }
        let mut reg = registry().write().unwrap();
        if let Some(cached) = reg.get(&key) {
            return Ok(cached.downcast_ref::<Self>().unwrap());
        }
        let val = Self::try_load()?;
        let leaked: &'static Self = Box::leak(Box::new(val));
        reg.insert(key, leaked);
        Ok(leaked)
    }

    /// 获取缓存实例，失败时 panic。
    fn get() -> &'static Self {
        Self::try_get().unwrap_or_else(|e| {
            panic!(
                "Failed to get cached config for {}: {e}",
                std::any::type_name::<Self>()
            )
        })
    }

    /// 尝试重新从文件加载配置并更新缓存。
    fn try_reload() -> Result<&'static Self, ConfigError> {
        let key = TypeId::of::<Self>();
        let mut reg = registry().write().unwrap();
        let val = Self::try_load()?;
        let leaked: &'static Self = Box::leak(Box::new(val));
        reg.insert(key, leaked);
        Ok(leaked)
    }

    /// 重新从文件加载配置并更新缓存，失败时 panic。
    fn reload() -> &'static Self {
        Self::try_reload().unwrap_or_else(|e| {
            panic!(
                "Failed to reload config for {}: {e}",
                std::any::type_name::<Self>()
            )
        })
    }
}

/// 为具体类型实现缓存
#[macro_export]
macro_rules! cached_config {
    ($type:ty) => {
        impl $crate::CachedConfig for $type {}
    };
}

/// 全局获取配置（使用缓存）
pub fn get_config<T: CachedConfig>() -> &'static T {
    T::get()
}

/// 尝试全局获取配置（使用缓存），返回 `Result`
pub fn try_get_config<T: CachedConfig>() -> Result<&'static T, ConfigError> {
    T::try_get()
}

/// 重新从文件加载配置并更新缓存
pub fn reload_config<T: CachedConfig>() -> &'static T {
    T::reload()
}

/// 尝试重新从文件加载配置并更新缓存，返回 `Result`
pub fn try_reload_config<T: CachedConfig>() -> Result<&'static T, ConfigError> {
    T::try_reload()
}

pub use anycms_config_macro::config;
