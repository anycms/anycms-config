//! 配置管理模块，支持全局缓存配置
use std::fs;

use serde::de::DeserializeOwned;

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
pub trait CachedConfig: Config + Sized {
    /// 获取缓存实例
    fn get() -> &'static Self;

    /// 重新从文件加载配置并更新缓存
    fn reload() -> &'static Self;
}

/// 为具体类型实现缓存
#[macro_export]
macro_rules! cached_config {
    ($type:ty) => {
        impl $crate::CachedConfig for $type {
            fn get() -> &'static Self {
                static INSTANCE: std::sync::RwLock<Option<$type>> =
                    std::sync::RwLock::new(None);
                let lock = INSTANCE.read().unwrap();
                if let Some(ref val) = *lock {
                    unsafe {
                        // SAFETY: The value lives in a static RwLock and is never dropped.
                        &*(val as *const $type)
                    }
                } else {
                    drop(lock);
                    let mut lock = INSTANCE.write().unwrap();
                    let val = <$type as $crate::Config>::load();
                    *lock = Some(val);
                    let ref_val = lock.as_ref().unwrap();
                    unsafe {
                        &*(ref_val as *const $type)
                    }
                }
            }

            fn reload() -> &'static Self {
                static INSTANCE: std::sync::RwLock<Option<$type>> =
                    std::sync::RwLock::new(None);
                let mut lock = INSTANCE.write().unwrap();
                let val = <$type as $crate::Config>::load();
                *lock = Some(val);
                let ref_val = lock.as_ref().unwrap();
                unsafe {
                    &*(ref_val as *const $type)
                }
            }
        }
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
