# Project Architecture & Structure

To keep our CLI clean, maintainable, and scalable, we organized the Rust codebase into a nested structure. This separates generic utilities from framework-specific commands.

## 📂 Directory Tree

Here is the current layout of the `src/` directory on the `staging` branch:

```text
src/
├── main.rs               # Entrypoint (handles CLI Clap parsing and routing)
├── commands/             # All CLI commands grouped by namespace
│   ├── mod.rs            # Registers the commands namespace
│   └── laravel/          # Laravel-specific commands namespace
│       ├── mod.rs        # Registers Laravel commands and local utils
│       ├── sailify.rs    # 'laravel sailify' command execution logic
│       └── utils/        # Laravel-specific local utilities
│           ├── mod.rs    # Registers local utils
│           └── env.rs    # Edits Laravel-specific ports in .env files
└── utils/                # Shared utilities
    ├── mod.rs            # Registers global utils
    └── ports.rs          # Shared port scanning logic (used across frameworks)
```

---

## 🔑 Key Architecture Rules

### 1. The `mod.rs` File
In Rust, when you declare a module folder (like `mod utils;` in `main.rs`), the compiler searches for either `src/utils.rs` OR `src/utils/mod.rs`. 
The `mod.rs` file acts as the gateway to the directory. Inside it, we declare what sub-files exist and whether they are public:
```rust
// In src/utils/mod.rs
pub mod ports; // Compile ports.rs and make it accessible
```

### 2. Private by Default
In Rust, everything is private to its file by default. If a command (like `sailify.rs`) wants to call a helper function in `ports.rs`, the helper function must be marked with the `pub` keyword:
```rust
// In src/utils/ports.rs
pub fn is_port_available(port: u16) -> bool { ... }
```

### 3. Absolute Root Reference (`crate::`)
Instead of using brittle relative paths (like `use ../../utils/ports`), Rust allows you to use the absolute root prefix `crate::` to reference anything starting from `src/`:
```rust
// In src/commands/laravel/sailify.rs
use crate::utils::ports;                  // Shared global utility
use crate::commands::laravel::utils::env; // Laravel-specific local utility
```
This keeps imports clean and avoids broken paths during refactoring.
