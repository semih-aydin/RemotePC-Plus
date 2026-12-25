use serde::Serialize;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use tokio::net::UdpSocket as TokioUdpSocket;

#[derive(Debug, Clone, Serialize)]
pub struct LanInterface {
    pub name: String,
    pub address: String,
    pub score: i32,
}

pub fn get_local_lan_ips() -> Vec<LanInterface> {
    let mut out = Vec::new();
    // Primary outbound route IP detection (fastest, zero external dependency)
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0")
        && sock.connect("8.8.8.8:80").is_ok()
        && let Ok(local_addr) = sock.local_addr()
        && let IpAddr::V4(v4) = local_addr.ip()
        && !v4.is_loopback()
        && !v4.is_link_local()
    {
        out.push(LanInterface {
            name: "Primary".to_string(),
            address: v4.to_string(),
            score: 100,
        });
    }
    if out.is_empty() {
        out.push(LanInterface {
            name: "Loopback".to_string(),
            address: Ipv4Addr::LOCALHOST.to_string(),
            score: 0,
        });
    }
    out
}

pub fn get_hostname() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "Windows-PC".to_string())
}

pub async fn run_udp_discovery(
    http_port: u16,
    https_port: u16,
    local_ip: String,
    all_ips: Vec<String>,
) {
    let Ok(sock) = TokioUdpSocket::bind("0.0.0.0:5055").await else {
        return;
    };
    let _ = sock.set_broadcast(true);
    let hostname = get_hostname();
    let mut buf = [0u8; 1024];

    loop {
        let Ok((len, peer)) = sock.recv_from(&mut buf).await else {
            continue;
        };
        let msg = String::from_utf8_lossy(&buf[..len]);
        if !msg.contains("DISCOVER_REMOTEPC") {
            continue;
        }

        let peer_prefix = peer
            .ip()
            .to_string()
            .split('.')
            .take(3)
            .collect::<Vec<_>>()
            .join(".");
        let best_ip = all_ips
            .iter()
            .find(|ip| ip.starts_with(&format!("{peer_prefix}.")))
            .cloned()
            .unwrap_or_else(|| local_ip.clone());

        let resp = serde_json::json!({
            "app": "RemotePC+",
            "name": hostname,
            "ip": best_ip,
            "ips": all_ips,
            "httpPort": http_port,
            "httpsPort": https_port,
        });

        if let Ok(bytes) = serde_json::to_vec(&resp) {
            let _ = sock.send_to(&bytes, peer).await;
        }
    }
}
