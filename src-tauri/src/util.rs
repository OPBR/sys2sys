// SPDX-License-Identifier: MIT OR Apache-2.0

use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

pub fn current_os() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else {
        "unknown"
    }
}

/// Interface names (case-insensitive substrings) that never carry the LAN
/// address a remote device should use: virtual, tunnel or local-only adapters.
const VIRTUAL_INTERFACE_HINTS: &[&str] = &[
    "vethernet",
    "hyper-v",
    "wsl",
    "vmware",
    "virtualbox",
    "vbox",
    "virtual",
    "docker",
    "tailscale",
    "zerotier",
    "wireguard",
    "openvpn",
    "vpn",
    "tap",
    "tun",
    "bluetooth",
    "loopback",
    "pseudo",
    "npcap",
    "wan miniport",
    "teredo",
    "isatap",
    "6to4",
    "hamachi",
    "radmin",
    "蓝牙",
    "虚拟",
    "隧道",
    "回环",
];

fn is_virtual_interface(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    VIRTUAL_INTERFACE_HINTS
        .iter()
        .any(|hint| lower.contains(hint) || name.contains(hint))
}

/// The IPv4 address the OS would use to reach the internet. It belongs to the
/// active default route and is the best candidate for peers on the LAN.
fn primary_ipv4() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    // Connecting a UDP socket only resolves a route; no packet is sent.
    socket.connect((Ipv4Addr::new(1, 1, 1, 1), 80)).ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(address) => Some(address),
        IpAddr::V6(_) => None,
    }
}

/// Verify the OS still routes this interface's own subnet through `ip`.
/// Static addresses left on disconnected adapters (a common Windows case)
/// fail this check and get dropped.
fn is_routable_local(ip: Ipv4Addr, prefix_len: u8) -> bool {
    // Point-to-point and host routes cannot be probed via a peer address.
    if !(1..=30).contains(&prefix_len) {
        return true;
    }

    let mask = u32::MAX << (32 - u32::from(prefix_len));
    let network = u32::from(ip) & mask;
    let broadcast = network | !mask;

    let mut probe = network.wrapping_add(1);
    if probe == u32::from(ip) || probe == broadcast {
        probe = network.wrapping_add(2);
    }
    if probe == u32::from(ip) || probe == broadcast {
        return true;
    }

    let Ok(socket) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)) else {
        return true;
    };
    if socket.connect((Ipv4Addr::from(probe), 9)).is_err() {
        return true;
    }

    matches!(
        socket.local_addr().map(|address| address.ip()),
        Ok(IpAddr::V4(source)) if source == ip
    )
}

/// Every usable LAN IPv4 address, best candidate first. Virtual adapters and
/// stale addresses on disconnected interfaces are excluded.
pub fn local_ipv4_addresses() -> Vec<String> {
    let primary = primary_ipv4();
    let mut candidates: Vec<(u8, u32, String)> = Vec::new();

    if let Ok(interfaces) = if_addrs::get_if_addrs() {
        for interface in interfaces {
            let if_addrs::IfAddr::V4(v4) = interface.addr else {
                continue;
            };
            let ip = v4.ip;
            if ip.is_loopback() || ip.is_link_local() || ip.is_unspecified() || ip.is_broadcast() {
                continue;
            }
            if is_virtual_interface(&interface.name) || !is_routable_local(ip, v4.prefixlen) {
                continue;
            }

            let text = ip.to_string();
            if candidates.iter().any(|(_, _, existing)| existing == &text) {
                continue;
            }

            let rank = if Some(ip) == primary {
                0
            } else if ip.is_private() {
                1
            } else {
                2
            };
            candidates.push((rank, u32::from(ip), text));
        }
    }

    // Showing a possibly-wrong address still beats showing none at all.
    if candidates.is_empty() {
        return unfiltered_ipv4_addresses();
    }

    candidates.sort_unstable();
    candidates
        .into_iter()
        .map(|(_, _, address)| address)
        .collect()
}

fn unfiltered_ipv4_addresses() -> Vec<String> {
    let mut addresses = std::collections::BTreeSet::new();

    if let Ok(interfaces) = if_addrs::get_if_addrs() {
        for interface in interfaces {
            if let if_addrs::IfAddr::V4(v4) = interface.addr {
                let ip = v4.ip;
                if !ip.is_loopback()
                    && !ip.is_link_local()
                    && !ip.is_unspecified()
                    && !ip.is_broadcast()
                {
                    addresses.insert(ip.to_string());
                }
            }
        }
    }

    addresses.into_iter().collect()
}

pub fn hostname() -> String {
    hostname::get()
        .ok()
        .and_then(|name| name.into_string().ok())
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "sys2sys".to_string())
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Notice {
    pub level: String,
    pub message: String,
}

pub fn emit_notice(app: &AppHandle, level: &str, message: impl Into<String>) {
    let _ = app.emit(
        "app-notice",
        Notice {
            level: level.to_string(),
            message: message.into(),
        },
    );
}

/// Simple constant-time comparison for authentication tags.
pub fn ct_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in left.iter().zip(right.iter()) {
        diff |= a ^ b;
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtual_interface_names_are_detected() {
        assert!(is_virtual_interface("vEthernet (WSL (Hyper-V firewall))"));
        assert!(is_virtual_interface("iNode VPN"));
        assert!(is_virtual_interface("Tailscale"));
        assert!(is_virtual_interface("VMware Network Adapter VMnet8"));
        assert!(!is_virtual_interface("WLAN"));
        assert!(!is_virtual_interface("以太网"));
    }

    #[test]
    fn local_addresses_are_plain_unicast() {
        for address in local_ipv4_addresses() {
            let parsed: Ipv4Addr = address.parse().expect("valid IPv4 address");
            assert!(!parsed.is_loopback());
            assert!(!parsed.is_link_local());
            assert!(!parsed.is_unspecified());
            assert!(!parsed.is_broadcast());
        }
    }
}
