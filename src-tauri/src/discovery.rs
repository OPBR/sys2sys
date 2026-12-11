// SPDX-License-Identifier: MIT OR Apache-2.0

use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use anyhow::{anyhow, Result};
use mdns_sd::{ServiceDaemon, ServiceEvent, ServiceInfo};
use parking_lot::RwLock;
use serde::Serialize;
use tauri::{AppHandle, Emitter};

pub const SERVICE_TYPE: &str = "_sys2sys._tcp.local.";

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredDevice {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub os: String,
    pub version: String,
    pub addresses: Vec<String>,
    pub fullname: String,
}

pub struct DiscoveryHandle {
    pub devices: Arc<RwLock<Vec<DiscoveredDevice>>>,
    daemon: ServiceDaemon,
    stop: Arc<AtomicBool>,
}

impl DiscoveryHandle {
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = self.daemon.shutdown();
    }
}

pub fn start(
    app: AppHandle,
    own_device_id: String,
) -> Result<(DiscoveryHandle, Vec<DiscoveredDevice>)> {
    let daemon = ServiceDaemon::new().map_err(|err| anyhow!("无法启动 mDNS：{err}"))?;
    let receiver = daemon
        .browse(SERVICE_TYPE)
        .map_err(|err| anyhow!("无法浏览局域网服务：{err}"))?;

    let devices = Arc::new(RwLock::new(Vec::new()));
    let stop = Arc::new(AtomicBool::new(false));

    let thread_devices = devices.clone();
    let thread_stop = stop.clone();
    std::thread::Builder::new()
        .name("sys2sys-discovery".to_string())
        .spawn(move || {
            let mut map: HashMap<String, DiscoveredDevice> = HashMap::new();

            while let Ok(event) = receiver.recv() {
                if thread_stop.load(Ordering::SeqCst) {
                    break;
                }

                match event {
                    ServiceEvent::ServiceResolved(info) => {
                        if let Some(device) = device_from_service(&info, &own_device_id) {
                            map.insert(device.fullname.clone(), device);
                            publish(&app, &thread_devices, &map);
                        }
                    }
                    ServiceEvent::ServiceRemoved(_service_type, fullname)
                        if map.remove(&fullname).is_some() =>
                    {
                        publish(&app, &thread_devices, &map);
                    }
                    _ => {}
                }
            }
        })
        .map_err(|err| anyhow!("无法启动发现线程：{err}"))?;

    // Give the browser a brief moment so a reopened viewer tab feels instant.
    Ok((
        DiscoveryHandle {
            devices,
            daemon,
            stop,
        },
        Vec::new(),
    ))
}

fn device_from_service(info: &ServiceInfo, own_device_id: &str) -> Option<DiscoveredDevice> {
    let id = info
        .get_property_val_str("id")
        .unwrap_or_default()
        .to_string();
    if id.is_empty() || id == own_device_id {
        return None;
    }

    // A host may advertise several addresses (LAN, VPN, virtual adapters).
    // Keep them all, but let the viewer try the most useful ones first.
    let mut addresses: Vec<String> = info
        .get_addresses_v4()
        .into_iter()
        .map(|address| address.to_string())
        .collect();
    addresses.sort_by_key(|address| {
        let parsed = address.parse::<Ipv4Addr>().ok();
        let rank = match parsed {
            Some(ip) if ip.is_private() => 0u8,
            Some(ip) if ip.is_loopback() || ip.is_link_local() => 2,
            _ => 1,
        };
        (rank, parsed.map(u32::from).unwrap_or(u32::MAX))
    });
    let host = addresses.first()?.clone();

    let name = info
        .get_property_val_str("name")
        .map(str::to_string)
        .unwrap_or_else(|| info.get_fullname().to_string());
    let os = info
        .get_property_val_str("os")
        .unwrap_or("unknown")
        .to_string();
    let version = info
        .get_property_val_str("version")
        .unwrap_or("0.0.0")
        .to_string();

    Some(DiscoveredDevice {
        id,
        name,
        host,
        port: info.get_port(),
        os,
        version,
        addresses,
        fullname: info.get_fullname().to_string(),
    })
}

fn publish(
    app: &AppHandle,
    devices: &Arc<RwLock<Vec<DiscoveredDevice>>>,
    map: &HashMap<String, DiscoveredDevice>,
) {
    let mut list: Vec<DiscoveredDevice> = map.values().cloned().collect();
    list.sort_by_key(|a| a.name.to_lowercase());

    let changed = {
        let current = devices.read();
        *current != list
    };
    if !changed {
        return;
    }

    *devices.write() = list.clone();
    let _ = app.emit("discovery-devices", list);
}
