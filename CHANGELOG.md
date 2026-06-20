## [0.9.0] - 2026-06-21

### 🚀 Features

- Add KDL config format support (opt-in `kdl` feature); `.kdl` files are selected by extension or the new `Config::FORMAT` override
- Introduce format-agnostic `ConfigValue` (`serde_json::Value`) as the intermediate representation, so merge / env-var / override / profile all run on one IR and future formats (JSON/YAML) can plug into the same pipeline

### 🚜 Refactor (Breaking)

- **Breaking**: replace internal `toml::Value` with `ConfigValue` (`serde_json::Value`); `set_override()` and `KeyEntry { default, current }` now take/hold `serde_json::Value`
- **Breaking**: rename `merge_toml` → `merge_config`
- **Breaking**: `ConfigError::Parse` now holds `Box<dyn Error + Send + Sync>` (was `toml::de::Error`) so it can carry errors from any parser
- TOML `datetime` degrades to an RFC3339 string in the IR (`String` fields are unaffected); `chrono`-typed fields may require chrono's `serde` feature to deserialize from the resulting string

### 🐛 Bug Fixes

- Fix parallel test races in `config_test.rs` (several tests shared `test_config.toml`); each test now uses an isolated struct + file path

### ⚠️ Notes

- KDL is opt-in: enable the `kdl` feature for `.kdl` support; TOML stays default-on with **zero migration** for existing configs

## [0.8.0] - 2026-06-03

### 🚀 Features

- Add hot-reload support, README, and .gitignore
- Compile-time config embedding with runtime deep merge
- Eliminate unsafe and add Result-based error handling
- Add env var override, validation hook, and file watching
- Add key-based dynamic config override with auto-registration
- Add profile-based config layer support (debug/release/staging)
- Add tracing logs for config loading and profile merge
- Enhance profile config tracing with detailed merge diagnostics
- Support type inference for single ${VAR:default} placeholders

### 🐛 Bug Fixes

- Use global TypeId registry for shared cache between get() and reload()
- Use explicit type hints (|int|float|bool) instead of auto-inference

### 🚜 Refactor

- Move examples back to crate directory
- Unify crate versions via workspace.package
- Use single root CHANGELOG and fix publish dependency version

### ⚙️ Miscellaneous Tasks

- Init
