// SPDX-License-Identifier: MIT OR Apache-2.0

use std::net::IpAddr;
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

/// Every non-loopback IPv4 address, primarily for display and mDNS.
pub fn local_ipv4_addresses() -> Vec<String> {
    let mut addresses = std::collections::BTreeSet::new();

    if let Ok(interfaces) = local_ip_address::list_afinet_netifas() {
        for (_name, ip) in interfaces {
            if let IpAddr::V4(v4) = ip {
                if !v4.is_loopback() && !v4.is_link_local() && !v4.is_unspecified() {
                    addresses.insert(v4.to_string());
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
