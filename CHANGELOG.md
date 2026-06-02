## [0.7.0] - 2026-06-02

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

### 🚜 Refactor

- Move examples back to crate directory
- Unify crate versions via workspace.package
- Use single root CHANGELOG and fix publish dependency version

### ⚙️ Miscellaneous Tasks

- Init
