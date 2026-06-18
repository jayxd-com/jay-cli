use crate::commands::laravel::sailify::{docker_sail_yaml, env};
use crate::utils::ports;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// Checks if laravel/sail is in composer.json, and installs it if missing
fn check_and_install_sail(project_dir: &Path) -> io::Result<()> {
    let composer_path = project_dir.join("composer.json");
    if !composer_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "composer.json not found. Make sure you run this command in a Laravel project root.",
        ));
    }

    let content = fs::read_to_string(&composer_path)?;

    // Check if laravel/sail is mentioned in composer.json
    if !content.contains("\"laravel/sail\"") {
        println!("📦 laravel/sail is missing from composer.json. Installing via composer...");

        let status = Command::new("composer")
            .args(["require", "laravel/sail", "--dev"])
            .current_dir(project_dir)
            .status()?;

        if !status.success() {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "Failed to execute 'composer require laravel/sail --dev'.",
            ));
        }
        println!("✅ Successfully installed laravel/sail.");
    } else {
        println!("✅ laravel/sail is already present in composer.json.");
    }

    Ok(())
}

use std::process::Stdio;

/// Runs php artisan sail:install interactively if no compose file exists
fn run_sail_install(project_dir: &Path) -> io::Result<()> {
    let compose_path = project_dir.join("compose.yaml");
    let docker_compose_path = project_dir.join("docker-compose.yml");

    // Only run if there is no existing compose file
    if !compose_path.exists() && !docker_compose_path.exists() {
        println!("🏗️ Running 'php artisan sail:install' (Interactive select)...");

        let status = Command::new("php")
            .args(["artisan", "sail:install"])
            .current_dir(project_dir)
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()?;

        if !status.success() {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "Failed to execute 'php artisan sail:install'.",
            ));
        }
        println!("✅ Generated compose.yaml.");
    } else {
        println!("✅ compose.yaml (or docker-compose.yml) already exists. Skipping sail:install.");
    }

    Ok(())
}

/// Executes the Sailify command logic: checks composer, configures Sail, scans ports, and updates .env
pub fn run(name_opt: Option<&str>) {
    // Determine the project name: use the passed argument, or fallback to the current directory name
    let detected_name = std::env::current_dir()
        .ok()
        .and_then(|path| {
            path.file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.to_string())
        })
        .unwrap_or_else(|| "laravel-project".to_string());

    let name = name_opt.unwrap_or(&detected_name);

    println!("🚀 Running Sailify module for project: {}", name);
    let current_dir = Path::new(".");

    // 1. Check & Install Laravel Sail (Composer)
    if let Err(e) = check_and_install_sail(current_dir) {
        eprintln!("❌ Composer Error: {}", e);
        std::process::exit(1);
    }

    // 2. Initialize Sail config if needed (Artisan)
    if let Err(e) = run_sail_install(current_dir) {
        eprintln!("❌ Sail Install Error: {}", e);
        std::process::exit(1);
    }

    // 3. Port Scanning
    println!("🔍 Scanning for 9 available ports...");
    let selected_ports = ports::get_available_ports(9, 30000);

    if selected_ports.len() < 8 {
        eprintln!("❌ Error: Could not find enough available ports.");
        std::process::exit(1);
    }
    println!("🔌 Selected ports: {:?}", selected_ports);

    // 4. Update .env
    println!("✍️  Updating .env file...");
    match env::update_env_file(current_dir, &selected_ports) {
        Ok(_) => {
            println!("✅ Successfully injected unique ports into .env!");
        }
        Err(e) => {
            eprintln!("❌ Error updating .env: {}", e);
            std::process::exit(1);
        }
    }

    // 5. Update compose.yaml
    println!("🐳 Updating compose.yaml with Traefik configurations...");
    match docker_sail_yaml::update_compose_yaml(current_dir, name) {
        Ok(_) => {
            println!("✅ Successfully updated compose.yaml with networks and Traefik labels!");
        }
        Err(e) => {
            eprintln!("❌ Error updating compose.yaml: {}", e);
            std::process::exit(1);
        }
    }
}
