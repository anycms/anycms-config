//! 配置管理模块，支持编译时内嵌、深度合并、全局缓存、环境变量覆盖、Profile 配置和热重载。
//!
//! # 错误处理
//!
//! 所有加载操作提供两组 API：
//! - `try_load()` / `try_get()` / `try_reload()` — 返回 `Result`，适合需要优雅降级的场景
//! - `load()` / `get()` / `reload()` — 失败时 panic，适合启动阶段配置不可缺的场景
//!
//! # Profile 配置
//!
//! 支持根据 profile 加载特定配置文件，自动在基础配置文件之后合并 profile 覆盖。
//!
//! Profile 检测优先级：
//! 1. `RUN_PROFILE` 环境变量（运行时覆盖，支持任意值如 `staging`、`production`）
//! 2. `cfg!(debug_assertions)` 编译时默认（`"debug"` 或 `"release"`）
//!
//! 文件命名规则：`app.toml` + profile `"debug"` → `app.debug.toml`
//!
//! ```text
//! 文件布局示例：
//! config/
//!   app.toml              # 公共基础配置
//!   app.debug.toml        # debug 覆盖（可选）
//!   app.release.toml      # release 覆盖（可选）
//!   app.staging.toml      # 自定义 profile（可选）
//! ```
//!
//! Profile 文件不存在时静默跳过，不影响加载。
//!
//! # 环境变量
//!
//! 支持两种环境变量覆盖方式（可叠加使用）：
//!
//! ## 1. 字符串插值 `${VAR}`
//!
//! 在 TOML 配置文件中使用 `${VAR}` 或 `${VAR:default}` 占位符，
//! 加载时自动替换为环境变量值：
//!
//! ```toml
//! database_url = "postgres://${DB_USER}:${DB_PASS}@${DB_HOST:localhost}:5432/mydb"
//! ```
//!
//! ## 2. ENV_PREFIX 前缀覆盖
//!
//! 设置 `ENV_PREFIX` 后，系统会扫描所有以该前缀开头的环境变量并覆盖配置值。
//! 使用 `__`（双下划线）表示嵌套路径：
//!
//! ```bash
//! APP_NAME=production APP_DATABASE__HOST=db.prod.com ./my-app
//! ```
//!
//! 映射规则：`APP_DATABASE__MAX_CONNECTIONS` → `database.max_connections`
//!
//! # 校验
//!
//! 实现 `Config::validate(&self)` 方法可在加载后自动执行校验逻辑。
//!
//! # 文件监听
//!
//! 启用 `watch` feature 后可使用 `watch_config::<T>()` 自动监听文件变更并热重载。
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

/// 全局配置覆盖注册表
fn overrides() -> &'static RwLock<HashMap<String, toml::Value>> {
    static OVERRIDES: OnceLock<RwLock<HashMap<String, toml::Value>>> = OnceLock::new();
    OVERRIDES.get_or_init(|| RwLock::new(HashMap::new()))
}

/// 注册配置覆盖值。
///
/// 在配置首次加载（`get_config` / `load`）之前调用，key 对应 `Config::KEY`。
/// `try_load()` 会在环境变量覆盖之后、反序列化之前应用此覆盖。
pub fn set_override(key: &str, value: toml::Value) {
    overrides().write().unwrap().insert(key.to_string(), value);
}

/// 移除已注册的配置覆盖值。
pub fn remove_override(key: &str) {
    overrides().write().unwrap().remove(key);
}

// ── KEY 自动注册表 ──────────────────────────────────────────────────

/// 已注册的配置 KEY 元数据，包含类型名和解析后的 TOML 值。
pub struct KeyEntry {
    /// 类型名（如 `my_app::AppConfig`）
    pub type_name: &'static str,
    /// 编译时内嵌的默认 TOML 值（仅 COMPILED_DEFAULT 解析结果）
    pub default: toml::Value,
    /// 当前生效的完整 TOML 值（合并了文件、环境变量、override 后的结果）
    pub current: toml::Value,
}

fn key_registry() -> &'static RwLock<HashMap<&'static str, KeyEntry>> {
    static KEY_REGISTRY: OnceLock<RwLock<HashMap<&'static str, KeyEntry>>> = OnceLock::new();
    KEY_REGISTRY.get_or_init(|| RwLock::new(HashMap::new()))
}

fn register_key_entry(key: &'static str, type_name: &'static str, default: toml::Value, current: toml::Value) {
    key_registry().write().unwrap().insert(key, KeyEntry {
        type_name,
        default,
        current,
    });
}

/// 返回所有已注册的 KEY 列表。
///
/// 仅在对应配置类型首次加载后才会有记录。
pub fn registered_keys() -> Vec<&'static str> {
    key_registry().read().unwrap().keys().copied().collect()
}

/// 获取指定 KEY 的元数据（类型名、默认值、当前值）。
pub fn get_key_entry(key: &str) -> Option<KeyEntry> {
    key_registry().read().unwrap().get(key).cloned()
}

impl Clone for KeyEntry {
    fn clone(&self) -> Self {
        KeyEntry {
            type_name: self.type_name,
            default: self.default.clone(),
            current: self.current.clone(),
        }
    }
}

/// 深度合并 TOML 值：override 中的字段覆盖 base，缺失字段保留 base 的值
pub fn merge_toml(base: &mut toml::Value, override_val: &toml::Value) {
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

// ── Profile 配置 ──────────────────────────────────────────────────────

/// 根据基础配置路径和 profile 名称推导 profile 配置文件路径。
///
/// # 示例
///
/// ```
/// assert_eq!(anycms_config::profile_path("config/app.toml", "debug"), "config/app.debug.toml");
/// assert_eq!(anycms_config::profile_path("config/app.toml", "release"), "config/app.release.toml");
/// ```
pub fn profile_path(base: &str, profile: &str) -> String {
    if let Some(stem) = base.strip_suffix(".toml") {
        format!("{stem}.{profile}.toml")
    } else {
        // 非 .toml 扩展名：在扩展名前插入 profile
        match base.rsplit_once('.') {
            Some((stem, ext)) => format!("{stem}.{profile}.{ext}"),
            None => format!("{base}.{profile}"),
        }
    }
}

/// 检测当前活跃的 profile 名称。
///
/// 优先级：
/// 1. `RUN_PROFILE` 环境变量（运行时覆盖，空值视为未设置）
/// 2. `cfg!(debug_assertions)` 编译时默认（`"debug"` 或 `"release"`）
pub fn detect_profile() -> String {
    match std::env::var("RUN_PROFILE") {
        Ok(p) if !p.is_empty() => p,
        _ => {
            if cfg!(debug_assertions) {
                "debug".to_string()
            } else {
                "release".to_string()
            }
        }
    }
}

/// 尝试加载 profile 配置文件。
///
/// 文件不存在时返回 `Ok(None)` 静默跳过，解析错误时返回 `Err`。
fn load_profile_toml(
    base_path: &str,
    profile: &str,
) -> Result<Option<toml::Value>, ConfigError> {
    let path = profile_path(base_path, profile);
    match fs::read_to_string(&path) {
        Ok(content) => {
            tracing::info!(
                profile = profile,
                path = %path,
                "Loading profile config, overriding base config"
            );
            let value: toml::Value = toml::from_str(&content).map_err(ConfigError::Parse)?;
            Ok(Some(value))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            tracing::debug!(
                profile = profile,
                path = %path,
                "Profile config not found, skipping"
            );
            Ok(None)
        }
        Err(e) => Err(ConfigError::Io(e)),
    }
}

// ── 环境变量解析 ──────────────────────────────────────────────────────

/// 占位符类型提示后缀
#[derive(Clone, Copy, PartialEq)]
enum PlaceholderType {
    Integer,
    Float,
    Boolean,
}

/// 去除占位符内容中的类型提示后缀（`|int`、`|float`、`|bool`）。
/// 仅在 `|` 之后是已知类型名称时才去除，否则保留原样。
fn strip_type_hint_suffix(var_part: &str) -> &str {
    if let Some(idx) = var_part.rfind('|') {
        let hint = &var_part[idx + 1..];
        if matches!(hint, "int" | "integer" | "float" | "f64" | "bool" | "boolean") {
            return &var_part[..idx];
        }
    }
    var_part
}

/// 从单个占位符 `"${...}"` 中提取类型提示。
/// 返回 `None` 表示无类型提示（保留为字符串）。
fn extract_type_hint(placeholder: &str) -> Option<PlaceholderType> {
    debug_assert!(placeholder.starts_with("${") && placeholder.ends_with('}'));
    let inner = &placeholder[2..placeholder.len() - 1];
    let idx = inner.rfind('|')?;
    let hint = &inner[idx + 1..];
    match hint {
        "int" | "integer" => Some(PlaceholderType::Integer),
        "float" | "f64" => Some(PlaceholderType::Float),
        "bool" | "boolean" => Some(PlaceholderType::Boolean),
        _ => None,
    }
}

/// 根据类型提示将解析结果转换为对应的 TOML 值。
fn convert_with_type_hint(resolved: &str, ptype: PlaceholderType) -> toml::Value {
    match ptype {
        PlaceholderType::Integer => {
            if let Ok(i) = resolved.parse::<i64>() {
                toml::Value::Integer(i)
            } else {
                toml::Value::String(resolved.to_string())
            }
        }
        PlaceholderType::Float => {
            if let Ok(f) = resolved.parse::<f64>() {
                toml::Value::Float(f)
            } else {
                toml::Value::String(resolved.to_string())
            }
        }
        PlaceholderType::Boolean => {
            if resolved.eq_ignore_ascii_case("true") {
                toml::Value::Boolean(true)
            } else if resolved.eq_ignore_ascii_case("false") {
                toml::Value::Boolean(false)
            } else {
                toml::Value::String(resolved.to_string())
            }
        }
    }
}

/// 解析字符串中的 `${VAR}` 和 `${VAR:default}` 占位符，替换为环境变量值。
///
/// - `${VAR}` → 环境变量值，未设置时保留原始文本
/// - `${VAR:default}` → 环境变量值，未设置时使用 default
/// - `${VAR:default|int}` → 同上，并标记为 integer 类型（由 resolve_env_vars 处理）
fn resolve_env_string(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '$' && chars.peek() == Some(&'{') {
            chars.next(); // skip '{'
            let mut var_part = String::new();
            while let Some(&nc) = chars.peek() {
                if nc == '}' {
                    chars.next();
                    break;
                }
                var_part.push(chars.next().unwrap());
            }
            // 去除类型提示后缀后再解析变量名和默认值
            let var_part = strip_type_hint_suffix(&var_part);
            let (var_name, default) = match var_part.find(':') {
                Some(pos) => (&var_part[..pos], Some(&var_part[pos + 1..])),
                None => (var_part, None),
            };
            match std::env::var(var_name) {
                Ok(val) => result.push_str(&val),
                Err(_) => match default {
                    Some(def) => result.push_str(def),
                    None => result.push_str(&format!("${{{var_name}}}")),
                },
            }
        } else {
            result.push(c);
        }
    }
    result
}

/// 判断字符串是否为单个 `${VAR}` 或 `${VAR:default}` 占位符（无其他文本）。
fn is_single_placeholder(s: &str) -> bool {
    if !s.starts_with("${") || !s.ends_with('}') {
        return false;
    }
    // 内部不含额外的 `${`，确保只有一个占位符
    s[2..s.len() - 1].find("${").is_none()
}

/// 递归遍历 TOML 值树，对所有字符串值解析环境变量占位符。
///
/// 当字符串为单个 `${...|type}` 占位符时，替换后根据类型提示转换为
/// integer / float / boolean。无类型提示的保持为字符串。
fn resolve_env_vars(value: &mut toml::Value) {
    match value {
        toml::Value::String(s) => {
            let original = s.clone();
            let resolved = resolve_env_string(s);
            if is_single_placeholder(&original) {
                if let Some(ptype) = extract_type_hint(&original) {
                    *value = convert_with_type_hint(&resolved, ptype);
                } else {
                    *s = resolved;
                }
            } else {
                *s = resolved;
            }
        }
        toml::Value::Table(table) => {
            for (_, v) in table.iter_mut() {
                resolve_env_vars(v);
            }
        }
        toml::Value::Array(arr) => arr.iter_mut().for_each(resolve_env_vars),
        _ => {}
    }
}

/// 根据环境变量前缀覆盖 TOML 配置值。
///
/// 映射规则：`PREFIX_SECTION__KEY` → `section.key`
/// 使用 `__`（双下划线）表示嵌套层级，单下划线视为键名的一部分。
fn apply_env_overrides(base: &mut toml::Value, prefix: &str) {
    if prefix.is_empty() {
        return;
    }
    for (key, value) in std::env::vars() {
        if let Some(rest) = key.strip_prefix(prefix) {
            if rest.is_empty() {
                continue;
            }
            let path: Vec<String> = rest.split("__").map(|s| s.to_lowercase()).collect();
            set_toml_path(base, &path, value);
        }
    }
}

/// 根据 TOML 路径设置值，自动创建中间表。
fn set_toml_path(value: &mut toml::Value, path: &[String], env_value: String) {
    if path.is_empty() {
        return;
    }
    if let toml::Value::Table(table) = value {
        if path.len() == 1 {
            table.insert(path[0].clone(), infer_toml_value(&env_value));
        } else {
            let child = table
                .entry(&path[0])
                .or_insert_with(|| toml::Value::Table(toml::map::Map::new()));
            set_toml_path(child, &path[1..], env_value);
        }
    }
}

/// 将环境变量字符串推断为合适的 TOML 值类型。
fn infer_toml_value(s: &str) -> toml::Value {
    if s.eq_ignore_ascii_case("true") {
        return toml::Value::Boolean(true);
    }
    if s.eq_ignore_ascii_case("false") {
        return toml::Value::Boolean(false);
    }
    if let Ok(i) = s.parse::<i64>() {
        return toml::Value::Integer(i);
    }
    if let Ok(f) = s.parse::<f64>() {
        return toml::Value::Float(f);
    }
    toml::Value::String(s.to_string())
}

// ── 错误类型 ─────────────────────────────────────────────────────────

/// 配置加载过程中可能发生的错误。
#[derive(Debug)]
pub enum ConfigError {
    /// 读取配置文件时发生 I/O 错误
    Io(std::io::Error),
    /// TOML 解析或反序列化失败
    Parse(toml::de::Error),
    /// 配置校验失败
    Validation(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::Io(err) => write!(f, "IO error: {err}"),
            ConfigError::Parse(err) => write!(f, "TOML parse error: {err}"),
            ConfigError::Validation(msg) => write!(f, "validation error: {msg}"),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConfigError::Io(err) => Some(err),
            ConfigError::Parse(err) => Some(err),
            ConfigError::Validation(_) => None,
        }
    }
}

// ── Config trait ─────────────────────────────────────────────────────

/// 配置 trait，定义配置加载行为。
///
/// 实现此 trait 的类型可以通过 `load()` 或 `try_load()` 加载配置，
/// 以编译时内嵌的默认配置为基础，运行时文件深度合并覆盖。
pub trait Config: Default + DeserializeOwned {
    /// 配置文件的路径
    const PATH: &'static str;

    /// 编译时内嵌的默认配置内容（通过 include_str! 嵌入）
    const COMPILED_DEFAULT: &'static str = "";

    /// 环境变量前缀，设置后自动扫描匹配的环境变量覆盖配置值。
    ///
    /// 例如设置为 `"APP_"` 后，`APP_NAME=prod` 会覆盖 `name` 字段，
    /// `APP_DATABASE__HOST=db.com` 会覆盖 `database.host` 字段。
    const ENV_PREFIX: &'static str = "";

    /// 配置覆盖键，设置后应用层可通过 `set_override()` 动态覆盖配置值。
    ///
    /// 例如设置为 `"app"` 后，`set_override("app", toml_value)` 会在此配置
    /// 加载时深度合并到基础配置上。
    const KEY: Option<&'static str> = None;

    /// 校验已加载的配置。覆盖此方法以添加自定义校验逻辑。
    fn validate(&self) -> Result<(), ConfigError> {
        Ok(())
    }

    /// 尝试加载配置，返回 `Result`。
    ///
    /// 加载流程：
    /// 1. 既无编译时默认也无运行时文件 → 返回 `Default`
    /// 2. 有编译时默认 → 作为基础
    /// 3. 运行时文件存在 → 深度合并到基础配置上
    /// 4. Profile 文件存在（如 `app.debug.toml`）→ 深度合并（文件不存在则跳过）
    /// 5. 解析 `${VAR}` 环境变量占位符
    /// 6. 应用 `ENV_PREFIX` 环境变量覆盖
    /// 7. 应用 `KEY` 对应的注册覆盖
    /// 8. 执行校验
    fn try_load() -> Result<Self, ConfigError> {
        let has_compiled = !Self::COMPILED_DEFAULT.is_empty();
        let runtime_result = fs::read_to_string(Self::PATH);

        // 既无编译时默认，运行时文件也不存在 → Default
        if !has_compiled {
            match &runtime_result {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
                Err(e) => {
                    return Err(ConfigError::Io(std::io::Error::new(
                        e.kind(),
                        e.to_string(),
                    )))
                }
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
                tracing::info!(path = Self::PATH, "Loading runtime config");
                let runtime: toml::Value = toml::from_str(&content).map_err(ConfigError::Parse)?;
                merge_toml(&mut base, &runtime);
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                tracing::debug!(path = Self::PATH, "Runtime config not found, using compiled defaults");
            }
            Err(e) => return Err(ConfigError::Io(e)),
        }

        // 合并 profile 特定配置文件（如 app.debug.toml / app.release.toml）
        let profile = detect_profile();
        let profile_file = profile_path(Self::PATH, &profile);
        tracing::info!(
            profile = %profile,
            profile_path = %profile_file,
            base_path = Self::PATH,
            type_name = std::any::type_name::<Self>(),
            "Detected config profile"
        );
        if let Some(profile_value) = load_profile_toml(Self::PATH, &profile)? {
            let before = base.clone();
            merge_toml(&mut base, &profile_value);
            tracing::debug!(
                before = %before,
                after = %base,
                "Profile config merged"
            );
        } else {
            tracing::warn!(
                path = %profile_file,
                "Profile config file not found, base config unchanged"
            );
        }

        // 解析 ${VAR} 环境变量占位符
        resolve_env_vars(&mut base);

        // 应用 ENV_PREFIX 环境变量覆盖
        apply_env_overrides(&mut base, Self::ENV_PREFIX);

        // 应用 KEY 对应的注册覆盖
        if let Some(key) = Self::KEY {
            // 记录 default（合并文件+环境变量之前）
            let default_snapshot = base.clone();
            if let Some(ov) = overrides().read().unwrap().get(key) {
                merge_toml(&mut base, ov);
            }
            // 记录 current（合并 override 之后）
            register_key_entry(
                key,
                std::any::type_name::<Self>(),
                default_snapshot,
                base.clone(),
            );
        }

        // 反序列化并校验
        let config: Self = base.try_into().map_err(ConfigError::Parse)?;
        config.validate()?;
        Ok(config)
    }

    /// 加载配置，失败时 panic。
    fn load() -> Self {
        Self::try_load().unwrap_or_else(|e| {
            panic!(
                "Failed to load config for {}: {e}",
                std::any::type_name::<Self>()
            )
        })
    }
}

// ── CachedConfig trait ───────────────────────────────────────────────

/// 带缓存的配置 trait。
///
/// 提供全局线程安全的配置缓存，首次访问时自动加载，支持热重载。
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

// ── 全局便捷函数 ─────────────────────────────────────────────────────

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

// ── 文件监听（feature-gated）──────────────────────────────────────────

#[cfg(feature = "watch")]
pub use notify;

/// 监听配置文件变更并自动热重载。
///
/// 返回的 watcher 必须保持存活，否则监听会停止。
///
/// ```ignore
/// let _watcher = watch_config::<AppConfig>().unwrap();
/// // 配置文件变更时会自动 reload 缓存
/// ```
#[cfg(feature = "watch")]
pub fn watch_config<T: CachedConfig>() -> Result<notify::RecommendedWatcher, ConfigError> {
    use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};

    let path = T::PATH.to_string();
    let profile_file = profile_path(T::PATH, &detect_profile());

    let mut watcher = RecommendedWatcher::new(
        move |res: Result<notify::Event, _>| {
            if let Ok(event) = res {
                if matches!(event.kind, EventKind::Modify(_)) {
                    let _ = T::try_reload();
                }
            }
        },
        notify::Config::default(),
    )
    .map_err(|e| ConfigError::Io(std::io::Error::new(std::io::ErrorKind::Other, e.to_string())))?;

    watcher
        .watch(std::path::Path::new(&path), RecursiveMode::NonRecursive)
        .map_err(|e| ConfigError::Io(std::io::Error::new(std::io::ErrorKind::Other, e.to_string())))?;

    // 同时监听 profile 特定配置文件（仅当文件存在时）
    if std::path::Path::new(&profile_file).exists() {
        watcher
            .watch(std::path::Path::new(&profile_file), RecursiveMode::NonRecursive)
            .map_err(|e| ConfigError::Io(std::io::Error::new(std::io::ErrorKind::Other, e.to_string())))?;
    }

    Ok(watcher)
}

pub use anycms_config_macro::config;
