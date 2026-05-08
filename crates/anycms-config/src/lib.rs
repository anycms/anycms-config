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

/// 配置trait，定义配置加载行为
pub trait Config: Default + DeserializeOwned {
    /// 配置文件的路径
    const PATH: &'static str;

    /// 加载配置（每次调用都会从文件读取）
    fn load() -> Self {
        match fs::read_to_string(Self::PATH) {
            Ok(content) => toml::from_str(&content).unwrap_or_else(|err| {
                panic!("Failed to parse config file at {}: {}", Self::PATH, err);
            }),
            Err(_) => Self::default(),
        }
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
