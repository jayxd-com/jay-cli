# Step 2: Port Scanning & .env Editing

For our Laravel `sailify` command, we need to scan for 8 free, non-colliding ports and write them to the project's local `.env` file under a specific auto-ports block.

---

## 🔍 Part 1: Port Checker logic (`utils/ports.rs`)

To scan for free ports, we attempt to bind a `TcpListener` to a port on `127.0.0.1`. If it succeeds, the port is free; if it fails, it means the port is already in use by another process.

```rust
use std::net::TcpListener;

pub fn is_port_available(port: u16) -> bool {
    // Attempt to open the TCP port
    TcpListener::bind(("127.0.0.1", port)).is_ok()
}

pub fn get_available_ports(count: usize, start_port: u16) -> Vec<u16> {
    let mut ports = Vec::new();
    let mut current_port = start_port;

    // Keep scanning until we collect the desired number of ports
    while ports.len() < count && current_port < 65535 {
        if is_port_available(current_port) {
            ports.push(current_port);
        }
        current_port += 1;
    }
    ports
}
```

---

## ✍️ Part 2: Updating the `.env` (`laravel/utils/env.rs`)

To modify the `.env` file safely without duplicating blocks, we read the file line-by-line, filter out any old `# --- SAILIFY AUTO PORTS ---` block, remove loose key duplicates, and append a fresh block with our new ports.

```rust
pub fn update_env_file(project_dir: &Path, ports: &[u16]) -> io::Result<()> {
    let env_path = project_dir.join(".env");
    
    // 1. Guard against missing file
    if !env_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "No .env file found...",
        ));
    }

    let content = fs::read_to_string(&env_path)?;
    
    let keys_to_remove = [
        "VITE_PORT",
        "FORWARD_DB_PORT",
        "FORWARD_REDIS_PORT",
        // ...
    ];

    let mut cleaned_lines = Vec::new();
    let mut in_sailify_block = false;

    // 2. Loop and filter lines
    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed == "# --- SAILIFY AUTO PORTS ---" {
            in_sailify_block = true;
            continue; // Skip the header
        }

        if in_sailify_block {
            if trimmed.is_empty() || (!trimmed.starts_with("#") && !trimmed.contains("=")) {
                in_sailify_block = false; // Stop skipping
            } else {
                continue; // Skip lines inside the auto-ports block
            }
        }

        // Clean duplicates elsewhere
        let is_duplicate = keys_to_remove
            .iter()
            .any(|key| trimmed.starts_with(&format!("{}=", key)));

        if is_duplicate {
            continue;
        }

        cleaned_lines.push(line.to_string());
    }

    // 3. Format the new block
    let new_block = format!(
        "\n# --- SAILIFY AUTO PORTS ---\n\
         VITE_PORT={}\n\
         FORWARD_DB_PORT={}\n\
         // ...",
        ports[0], ports[1] // ...
    );

    let mut output = cleaned_lines.join("\n");
    if !output.ends_with('\n') {
        output.push('\n');
    }
    output.push_str(&new_block);

    // 4. Write back
    fs::write(env_path, output)?;
    Ok(())
}
```
