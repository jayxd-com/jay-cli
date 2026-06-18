use indoc::formatdoc;
use std::fs;
use std::io;
use std::path::Path;

/// Safely updates the .env file with unique ports specific to Laravel Sail
pub fn update_env_file(project_dir: &Path, ports: &[u16]) -> io::Result<()> {
    let env_path = project_dir.join(".env");

    // Guard clause: Make sure the .env file exists
    if !env_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "No .env file found in the current directory. Make sure you run this in a Laravel project folder.",
        ));
    }

    // Read the file contents
    let content = fs::read_to_string(&env_path)?;

    // Keys we want to replace/inject
    let keys_to_remove = [
        "SAIL_COMPOSE",
        "VITE_PORT",
        "FORWARD_DB_PORT",
        "FORWARD_REDIS_PORT",
        "FORWARD_MAILPIT_PORT",
        "FORWARD_MAILPIT_DASHBOARD_PORT",
        "FORWARD_TYPESENSE_PORT",
        "FORWARD_MEILISEARCH_PORT",
        "FORWARD_RUSTFS_PORT",
        "FORWARD_RUSTFS_CONSOLE_PORT",
    ];

    let mut cleaned_lines = Vec::new();
    let mut in_sailify_block = false;

    // Process lines one by one
    for line in content.lines() {
        let trimmed = line.trim();

        // If we hit our block header, start skipping
        if trimmed == "# --- SAILIFY AUTO PORTS ---" {
            in_sailify_block = true;
            continue;
        }

        if in_sailify_block {
            // Stop skipping when we hit a blank line or a line that isn't part of our block
            if trimmed.is_empty() || (!trimmed.starts_with("#") && !trimmed.contains("=")) {
                in_sailify_block = false;
            } else {
                continue; // Skip lines inside the auto-ports block
            }
        }

        // Also clean up any loose keys that might exist elsewhere in the file to avoid duplicates
        let is_duplicate_key = keys_to_remove
            .iter()
            // .any(|key| trimmed.starts_with(&format!("{}=", key)));
            .any(|key| trimmed.starts_with(key) && trimmed.get(key.len()..=key.len()) == Some("="));

        if is_duplicate_key {
            continue;
        }

        cleaned_lines.push(line.to_string());
    }

    // Format the new port block
    let new_block = formatdoc!(
        "

        # --- SAILIFY AUTO PORTS ---
        SAIL_COMPOSE=compose.yaml
        VITE_PORT={}
        FORWARD_DB_PORT={}
        FORWARD_REDIS_PORT={}
        FORWARD_MAILPIT_PORT={}
        FORWARD_MAILPIT_DASHBOARD_PORT={}
        FORWARD_TYPESENSE_PORT={}
        FORWARD_MEILISEARCH_PORT={}
        FORWARD_RUSTFS_PORT={}
        FORWARD_RUSTFS_CONSOLE_PORT={}
        ",
        ports[0],
        ports[1],
        ports[2],
        ports[3],
        ports[4],
        ports[5],
        ports[6],
        ports[7],
        ports[8]
    );

    // Join remaining lines and append the new block
    let mut output = cleaned_lines.join("\n");
    if !output.ends_with('\n') {
        output.push('\n');
    }
    output.push_str(&new_block);

    // Write the modified content back
    fs::write(env_path, output)?;
    Ok(())
}
