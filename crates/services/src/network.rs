/// Network Utilities — Port checking, public IP detection
use std::net::{TcpListener, UdpSocket};

pub struct NetworkUtils;

impl NetworkUtils {
    /// Check if a TCP port is available
    pub fn is_tcp_port_available(port: u16) -> bool {
        TcpListener::bind(format!("0.0.0.0:{}", port)).is_ok()
    }

    /// Check if a UDP port is available
    pub fn is_udp_port_available(port: u16) -> bool {
        UdpSocket::bind(format!("0.0.0.0:{}", port)).is_ok()
    }

    /// Check if a port is available (both TCP and UDP)
    pub fn is_port_available(port: u16) -> bool {
        Self::is_tcp_port_available(port) && Self::is_udp_port_available(port)
    }

    /// Get the public IP address
    pub async fn get_public_ip() -> Result<String, String> {
        let response = reqwest::get("https://api.ipify.org")
            .await
            .map_err(|e| format!("Failed to get public IP: {}", e))?;

        response
            .text()
            .await
            .map_err(|e| format!("Failed to read IP response: {}", e))
    }

    /// Get the local IP address
    pub fn get_local_ip() -> Result<String, String> {
        local_ip_address::local_ip()
            .map(|ip| ip.to_string())
            .map_err(|e| format!("Failed to get local IP: {}", e))
    }

    /// Find the next available port starting from the given port
    pub fn find_available_port(start_port: u16) -> u16 {
        let mut port = start_port;
        while port < 65535 {
            if Self::is_port_available(port) {
                return port;
            }
            port += 1;
        }
        start_port
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_port_occupied_by_tcp_listener_is_reported_unavailable() {
        let listener = TcpListener::bind("0.0.0.0:0").unwrap();
        let port = listener.local_addr().unwrap().port();

        assert!(
            !NetworkUtils::is_tcp_port_available(port),
            "a port with a live TCP listener must not be reported available"
        );
        // is_port_available requires BOTH tcp and udp free -- an occupied tcp port
        // must fail the combined check even if udp on that port is free.
        assert!(!NetworkUtils::is_port_available(port));
    }

    #[test]
    fn test_port_occupied_by_udp_socket_is_reported_unavailable() {
        let socket = UdpSocket::bind("0.0.0.0:0").unwrap();
        let port = socket.local_addr().unwrap().port();

        assert!(!NetworkUtils::is_udp_port_available(port));
        assert!(!NetworkUtils::is_port_available(port));
    }

    #[test]
    fn test_find_available_port_skips_occupied_port() {
        let listener = TcpListener::bind("0.0.0.0:0").unwrap();
        let occupied_port = listener.local_addr().unwrap().port();

        let found = NetworkUtils::find_available_port(occupied_port);
        assert_ne!(
            found, occupied_port,
            "must not return a port it just found occupied"
        );

        drop(listener);
    }

    #[test]
    fn test_find_available_port_returns_the_start_port_when_free() {
        // Confirm both TCP and UDP are free (matching `is_port_available`) so another
        // parallel test or OS UDP binding cannot race with a TCP-only probe.
        let mut candidate = 0u16;
        for _ in 0..16 {
            let tcp = TcpListener::bind("0.0.0.0:0").unwrap();
            let port = tcp.local_addr().unwrap().port();
            if UdpSocket::bind(("0.0.0.0", port)).is_ok() {
                candidate = port;
                break;
            }
        }
        assert_ne!(
            candidate, 0,
            "expected to find a free TCP+UDP ephemeral port"
        );
        assert_eq!(NetworkUtils::find_available_port(candidate), candidate);
    }
}
