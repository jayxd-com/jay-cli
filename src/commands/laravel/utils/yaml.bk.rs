use std::fs;
use std::io;
use std::path::Path;

/// Modifies the compose.yaml file to configure Traefik routing, networks, and labels
pub fn update_compose_yaml(project_dir: &Path, project_name: &str) -> io::Result<()> {
    let compose_path = project_dir.join("compose.yaml");
    let docker_compose_path = project_dir.join("docker-compose.yml");

    if compose_path.exists() {
        modify_yaml_file(&compose_path, project_name)
    } else if docker_compose_path.exists() {
        modify_yaml_file(&docker_compose_path, project_name)
    } else {
        Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Neither compose.yaml nor docker-compose.yml was found in the project directory.",
        ))
    }
}

fn modify_yaml_file(path: &Path, project_name: &str) -> io::Result<()> {
    let content = fs::read_to_string(path)?;
    let mut lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();

    // 1. Clean up any existing Traefik labels blocks to prevent duplicate appends on re-runs
    let mut cleaned_lines = Vec::new();
    let mut skipping = false;
    for line in lines {
        let trimmed = line.trim();
        if trimmed == "# --- JAY-CLI-WEB-TRAEFIK-START ---" {
            skipping = true;
            continue;
        }
        if skipping {
            if trimmed == "# --- JAY-CLI-WEB-TRAEFIK-END ---" {
                skipping = false;
            }
            continue;
        }
        cleaned_lines.push(line);
    }
    lines = cleaned_lines;

    // 2. Build the Traefik labels block from the stub
    // We embed the stub file directly into our binary at compile time using include_str!
    let stub_content = include_str!("../stubs/sail-compose.yaml.stub");
    
    // We extract only the label lines starting from index 25 (line 26) to 51 (line 52)
    let label_lines: Vec<&str> = stub_content
        .lines()
        .skip(25)
        .collect();

    let mut formatted_labels = String::new();
    for l in label_lines {
        // Substitute the placeholder PROJECT_NAME with the actual project name
        let replaced = l.replace("PROJECT_NAME", project_name);
        formatted_labels.push_str(&format!("            {}\n", replaced.trim_start()));
    }

    // 3. Inject '- gateway' network and Traefik labels inside the laravel.test service block
    let mut result_lines = Vec::new();
    let mut in_laravel_test = false;
    let mut labels_added = false;

    let mut i = 0;
    while i < lines.len() {
        let line = &lines[i];
        let trimmed = line.trim();
        result_lines.push(line.clone());

        if trimmed == "laravel.test:" {
            in_laravel_test = true;
        } else if in_laravel_test && line.starts_with("    ") && !line.starts_with("        ") {
            // We left the laravel.test service block indents
            in_laravel_test = false;
        }

        if in_laravel_test {
            if trimmed == "networks:" {
                // Ensure "- gateway" is present in the networks list
                let mut has_gateway = false;
                let mut j = i + 1;
                while j < lines.len() && lines[j].starts_with("            -") {
                    if lines[j].trim() == "- gateway" {
                        has_gateway = true;
                    }
                    j += 1;
                }
                if !has_gateway {
                    result_lines.push("            - gateway".to_string());
                }
            }

            // Inject the Traefik labels block right after the standard "- sail" network is defined
            if trimmed == "- sail" && !labels_added {
                result_lines.push("        labels:".to_string());
                // Strip the trailing newline from the formatted block to match joining
                result_lines.push(formatted_labels.trim_end().to_string());
                labels_added = true;
            }
        }
        i += 1;
    }
    lines = result_lines;

    // 4. Inject 'gateway' to the global 'networks' root block
    let mut final_lines = Vec::new();
    let mut in_global_networks = false;
    let mut gateway_added_globally = false;

    let mut i = 0;
    while i < lines.len() {
        let line = &lines[i];
        let trimmed = line.trim();
        final_lines.push(line.clone());

        if line.starts_with("networks:") {
            in_global_networks = true;
        } else if in_global_networks && line.trim().is_empty() {
            in_global_networks = false;
        } else if in_global_networks && !line.starts_with("    ") && !line.starts_with("networks:") {
            in_global_networks = false;
        }

        if in_global_networks {
            if trimmed == "sail:" {
                // Make sure gateway is not already defined
                let mut has_global_gateway = false;
                let mut j = 0;
                while j < lines.len() {
                    if lines[j].trim() == "gateway:" {
                        has_global_gateway = true;
                    }
                    j += 1;
                }
                
                // Inject right after the sail driver definition
                if !has_global_gateway && !gateway_added_globally {
                    if i + 1 < lines.len() && lines[i + 1].trim().starts_with("driver:") {
                        final_lines.push(lines[i + 1].clone()); // push driver line
                        final_lines.push("    gateway:".to_string());
                        final_lines.push("        external: true".to_string());
                        gateway_added_globally = true;
                        i += 1; // skip driver line in next iteration
                    }
                }
            }
        }
        i += 1;
    }

    let output = final_lines.join("\n");
    fs::write(path, output)?;
    Ok(())
}
