use std::fs;
use std::path::Path;
use yaml_serde::{Mapping, Sequence, Value}; // yaml_serde re-exports these standard types safely

pub fn update_compose_yaml(
    project_dir: &Path,
    project_name: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // 1. Resolve path automatically without brittle line counters
    let path = if project_dir.join("compose.yaml").exists() {
        project_dir.join("compose.yaml")
    } else {
        project_dir.join("sail-compose.yml")
    };

    let content = fs::read_to_string(&path)?;

    // 2. Structural Parsing: Read text data safely into an in-memory tree configuration map
    let mut doc: Value = yaml_serde::from_str(&content)?;

    // 3. Navigate into the services map block
    if let Some(services) = doc.get_mut("services") {
        if let Some(app) = services.get_mut("laravel.test") {
            let app_map = app
                .as_mapping_mut()
                .ok_or("Invalid laravel.test service structure")?;

            // 4. Remove standard port '80' binding seamlessly since Traefik handles the web routing layer
            if let Some(ports) = app_map.get_mut("ports") {
                if let Some(ports_seq) = ports.as_sequence_mut() {
                    ports_seq.retain(|p| !p.as_str().unwrap_or("").contains(":80"));
                }
            }

            // 5. Inject gateway service networks entry cleanly
            let networks = app_map
                .entry(Value::String("networks".into()))
                .or_insert_with(|| Value::Sequence(Sequence::new()));

            if let Some(net_seq) = networks.as_sequence_mut() {
                if !net_seq.contains(&Value::String("gateway".into())) {
                    net_seq.push(Value::String("gateway".into()));
                }
            }

            // 6. Dynamic Port Selection (Octane vs Standard profile)
            let target_port = "80";

            // 7. Dynamic Traefik Reverse-Proxy Vector array mapping
            let label_strings = vec![
                // --- JAY-CLI-WEB-TRAEFIK-START ---
                "traefik.enable=true".to_string(),
                "traefik.docker.network=gateway".to_string(),
                // --- ALIGNED PRIMARY API ROUTER (HTTPS) ---
                format!(
                    "traefik.http.routers.{}-local.entrypoints=websecure",
                    project_name
                ),
                format!(
                    "traefik.http.routers.{}-local.rule=Host(`{}.local.jayxd.com`)",
                    project_name, project_name
                ),
                format!("traefik.http.routers.{}-local.tls=true", project_name),
                format!(
                    "traefik.http.routers.{}-local.service={}-local",
                    project_name, project_name
                ),
                // --- ALIGNED NON-TLS FALLBACK ROUTER (HTTP) ---
                format!(
                    "traefik.http.routers.{}-local-http.entrypoints=web",
                    project_name
                ),
                format!(
                    "traefik.http.routers.{}-local-http.rule=Host(`{}.local.jayxd.com`)",
                    project_name, project_name
                ),
                format!(
                    "traefik.http.routers.{}-local-http.middlewares={}-local-https-redirect",
                    project_name, project_name
                ),
                format!(
                    "traefik.http.routers.{}-local-http.service={}-local",
                    project_name, project_name
                ),
                // --- MIDDLEWARE & LOAD BALANCER PORT COUPLING ---
                format!(
                    "traefik.http.middlewares.{}-local-https-redirect.redirectscheme.scheme=https",
                    project_name
                ),
                format!(
                    "traefik.http.services.{}-local.loadbalancer.server.port={}",
                    project_name, target_port
                ),
                // --- JAY-CLI-WEB-TRAEFIK-END ---
            ];

            // Map standard vector entries into pure YAML value nodes to overwrite the 'labels:' block safely
            let label_nodes: Vec<Value> = label_strings.into_iter().map(Value::String).collect();
            app_map.insert(Value::String("labels".into()), Value::Sequence(label_nodes));
        }
    }

    // 8. Ensure external gateway mapping is explicitly registered in global networks root block
    let global_networks = doc
        .as_mapping_mut()
        .unwrap()
        .entry(Value::String("networks".into()))
        .or_insert_with(|| Value::Mapping(Mapping::new()));

    let mut ext_config = Mapping::new();
    ext_config.insert(Value::String("external".into()), Value::Bool(true));

    global_networks
        .as_mapping_mut()
        .unwrap()
        .insert(Value::String("gateway".into()), Value::Mapping(ext_config));

    // 9. Re-serialize using the maintained yaml_serde engine and write completely clean YAML to disk
    let output_yaml = yaml_serde::to_string(&doc)?;

    // 3. Post-Processing String Injection: intercept lines to append comment layouts
    let mut final_lines = Vec::new();

    for line in output_yaml.lines() {
        let trimmed = line.trim();
        if trimmed == "labels:" {
            final_lines.push(line.to_string());
            final_lines.push("          # --- JAY-CLI-WEB-TRAEFIK-START ---".to_string());
            continue;
        }

        if trimmed.contains("traefik.http.routers.") && trimmed.ends_with(".entrypoints=websecure")
        {
            // Right before each routing block definition, drop your separation line comment
            final_lines.push("".to_string());
            final_lines.push("          # --- ALIGNED PRIMARY API ROUTER (HTTPS) ---".to_string());
        }

        if trimmed.contains("traefik.http.routers.") && trimmed.ends_with(".entrypoints=web") {
            // Right before each routing block definition, drop your separation line comment
            final_lines.push("".to_string());
            final_lines
                .push("          # --- ALIGNED NON-TLS FALLBACK ROUTER (HTTP) ---".to_string());
        }

        if trimmed.contains("traefik.http.middlewares.")
            && trimmed.ends_with(".redirectscheme.scheme=https")
        {
            // Right before each routing block definition, drop your separation line comment
            final_lines.push("".to_string());
            final_lines
                .push("          # --- MIDDLEWARE & LOAD BALANCER PORT COUPLING ---".to_string());
        }

        final_lines.push(line.to_string());

        // Cap off the end of your block safely if it is the last item in the sequence block
        if trimmed.contains("loadbalancer.server.port=") {
            final_lines.push("          # --- JAY-CLI-WEB-TRAEFIK-END ---".to_string());
        }
    }

    // fs::write(path, output_yaml)?;
    fs::write(path, final_lines.join("\n"))?;

    Ok(())
}
