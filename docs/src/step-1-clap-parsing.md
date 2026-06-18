# Step 1: Argument Parsing with Clap

Our first step was setting up argument parsing. We wanted to parse namespaces (like `laravel`) and subcommands (like `sailify [name]`). We used the **`clap`** crate to make this declarative and fast.

## 📦 Setting Up Dependencies
In `Cargo.toml`, we imported `clap` with the `derive` feature enabled, which allows us to parse command-line arguments directly into standard Rust structs and enums:
```toml
[dependencies]
clap = { version = "4.4", features = ["derive"] }
```

---

## 🛠️ The CLI Parser Code
Here is how we set up the argument parsing in `src/main.rs`:

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "jay-cli")]
#[command(about = "Agency-Grade Laravel Scaffolding Tool", version = "0.2.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Laravel namespace commands
    Laravel {
        #[command(subcommand)]
        subcommand: LaravelCommands,
    },
}

#[derive(Subcommand)]
enum LaravelCommands {
    /// Configure Traefik SSL & dev.test domains for a project
    Sailify {
        /// The name of the project
        name: String,
    },
}
```

---

## 🎓 Core Rust Concepts Learned

### 1. Macro Attributes (`#[derive(Parser)]`)
Attributes starting with `#` tell the compiler to execute code-generation macros.
* `#[derive(Parser)]` generates all the complex string parsing, terminal input checking, and validation behind the scenes, mapping the input to our `Cli` struct.
* `#[command(...)]` configures help messages, version data, and utility titles.

### 2. Structs vs Enums
* **Struct**: Group of variables. `Cli` is a struct containing a single field `command`.
* **Enum**: A data type that represents one of several possible variations. In Rust, enums are extremely powerful because their variants can hold inner data:
  * `Commands::Laravel` holds a nested subcommand enum.
  * `LaravelCommands::Sailify` holds a `name: String` field representing the positional argument.

### 3. Exhaustive Pattern Matching (`match`)
In `main.rs`, we handle the arguments using `match`:
```rust
match &cli.command {
    Commands::Laravel { subcommand } => match subcommand {
        LaravelCommands::Sailify { name } => {
            commands::laravel::sailify::run(name);
        }
    },
}
```
Rust's `match` is **exhaustive**—the compiler forces you to handle every single variant of the enum. If you add a new subcommand but forget to add it to the `match` block, the compiler will fail to build, ensuring you never miss a route.
