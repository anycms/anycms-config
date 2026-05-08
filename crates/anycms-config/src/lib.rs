//! 配置管理模块，支持全局缓存配置
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::fs;
use std::sync::{OnceLock, RwLock};

use serde::de::DeserializeOwned;

fn registry() -> &'static RwLock<HashMap<TypeId, Box<dyn Any + Send + Sync>>> {
    static REGISTRY: OnceLock<RwLock<HashMap<TypeId, Box<dyn Any + Send + Sync>>>> =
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

/// 配置trait，定义配置加载行为
pub trait Config: Default + DeserializeOwned {
    /// 配置文件的路径
    const PATH: &'static str;

    /// 编译时内嵌的默认配置内容（通过 include_str! 嵌入）
    const COMPILED_DEFAULT: &'static str = "";

    /// 加载配置：以编译时内嵌内容为基础，运行时文件深度合并覆盖
    fn load() -> Self {
        let has_compiled = !Self::COMPILED_DEFAULT.is_empty();
        let runtime_content = fs::read_to_string(Self::PATH).ok();

        // 既无编译时默认也无运行时文件 → Default
        if !has_compiled && runtime_content.is_none() {
            return Self::default();
        }

        // 解析编译时默认作为基础
        let mut base: toml::Value = if has_compiled {
            toml::from_str(Self::COMPILED_DEFAULT).unwrap_or_else(|err| {
                panic!(
                    "Failed to parse compiled default config for {}: {}",
                    std::any::type_name::<Self>(),
                    err
                );
            })
        } else {
            toml::Value::Table(toml::map::Map::new())
        };

        // 运行时文件深度合并到基础配置上
        if let Some(content) = runtime_content {
            let runtime: toml::Value = toml::from_str(&content).unwrap_or_else(|err| {
                panic!("Failed to parse config file at {}: {}", Self::PATH, err);
            });
            merge_toml(&mut base, &runtime);
        }

        base.try_into().unwrap_or_else(|err| {
            panic!(
                "Failed to deserialize config for {}: {}",
                std::any::type_name::<Self>(),
                err
            )
        })
    }
}

/// 带缓存的配置trait
pub trait CachedConfig: Config + Sized + Send + Sync + 'static {
    /// 获取缓存实例
    fn get() -> &'static Self {
        let key = TypeId::of::<Self>();
        {
            let reg = registry().read().unwrap();
            if let Some(cached) = reg.get(&key) {
                let r = cached.downcast_ref::<Self>().unwrap();
                return unsafe { &*(r as *const Self) };
            }
        }
        let mut reg = registry().write().unwrap();
        if let Some(cached) = reg.get(&key) {
            let r = cached.downcast_ref::<Self>().unwrap();
            return unsafe { &*(r as *const Self) };
        }
        let val = Self::load();
        reg.insert(key, Box::new(val));
        let r = reg.get(&key).unwrap().downcast_ref::<Self>().unwrap();
        unsafe { &*(r as *const Self) }
    }

    /// 重新从文件加载配置并更新缓存
    fn reload() -> &'static Self {
        let key = TypeId::of::<Self>();
        let mut reg = registry().write().unwrap();
        let val = Self::load();
        reg.insert(key, Box::new(val));
        let r = reg.get(&key).unwrap().downcast_ref::<Self>().unwrap();
        unsafe { &*(r as *const Self) }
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

/// 重新从文件加载配置并更新缓存
pub fn reload_config<T: CachedConfig>() -> &'static T {
    T::reload()
}

pub use anycms_config_macro::config;
