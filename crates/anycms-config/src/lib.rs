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
}

/// 为具体类型实现缓存
#[macro_export]
macro_rules! cached_config {
    ($type:ty) => {
        impl $crate::CachedConfig for $type {
            fn get() -> &'static Self {
                static INSTANCE: std::sync::OnceLock<$type> = std::sync::OnceLock::new();
                INSTANCE.get_or_init(|| <$type as $crate::Config>::load())
            }
        }
    };
}

/// 全局获取配置（使用缓存）
pub fn get_config<T: CachedConfig>() -> &'static T {
    T::get()
}

pub use anycms_config_macro::config;
