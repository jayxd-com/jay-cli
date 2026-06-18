use std::net::TcpListener;

/// Checks if a port is available on the local machine
pub fn is_port_available(port: u16) -> bool {
    TcpListener::bind(("127.0.0.1", port)).is_ok()
}

/// Finds the requested number of available ports starting from a base port
pub fn get_available_ports(count: usize, start_port: u16) -> Vec<u16> {
    let mut ports = Vec::new();
    let mut current_port = start_port;

    while ports.len() < count && current_port < 65535 {
        if is_port_available(current_port) {
            ports.push(current_port);
        }
        current_port += 1;
    }
    ports
}
