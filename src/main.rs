use clap::{Parser, Subcommand};

// 1. Declare our top-level modules
mod commands;
mod utils;

/// 🦁 Jay-CLI | Agency-Grade Laravel Scaffolding Tool
#[derive(Parser)]
#[command(name = "jay-cli")]
#[command(about = "Agency-Grade Laravel Scaffolding Tool", long_about = None)]
#[command(version = "0.2.0")]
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
        /// The name of the project (defaults to current folder name)
        name: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Laravel { subcommand } => match subcommand {
            LaravelCommands::Sailify { name } => {
                // Route execution to our dedicated laravel::sailify command module
                commands::laravel::sailify::sailify::run(name.as_deref());
            }
        },
    }
}
