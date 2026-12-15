// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::capture::{self, MonitorInfo};
use crate::discovery::{self, DiscoveredDevice};
use crate::host::{self, HostStatus};
use crate::permissions::{self, PermissionState};
use crate::protocol::InputEvent;
use crate::settings::Settings;
use crate::state::AppState;
use crate::util;
use crate::viewer::{self, ConnectionState, ViewerInfo, ViewerOutbound};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub device_name: String,
    pub device_id: String,
    pub platform: String,
    pub hostname: String,
    pub addresses: Vec<String>,
    pub app_version: String,
}

#[tauri::command]
pub fn get_system_info(state: State<'_, AppState>) -> SystemInfo {
    let settings = state.settings.read().clone();
    SystemInfo {
        device_name: settings.device_name,
        device_id: settings.device_id,
        platform: util::current_os().to_string(),
        hostname: util::hostname(),
        addresses: util::local_ipv4_addresses(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Settings {
    state.settings.read().clone()
}

#[tauri::command]
pub fn update_settings(
    state: State<'_, AppState>,
    mut settings: Settings,
) -> Result<Settings, String> {
    settings.device_id = state.settings.read().device_id.clone();
    let settings = settings.normalized();
    settings
        .save()
        .map_err(|err| format!("保存设置失败：{err}"))?;
    *state.settings.write() = settings.clone();

    if let Some(host) = state.host.lock().as_ref() {
        host.apply_settings(&settings);
    }

    Ok(settings)
}

#[tauri::command]
pub async fn list_monitors() -> Result<Vec<MonitorInfo>, String> {
    tauri::async_runtime::spawn_blocking(capture::list_monitors)
        .await
        .map_err(|err| format!("读取显示器失败：{err}"))?
        .map_err(|err| err.to_string())
}

#[tauri::command]
pub fn check_permissions() -> PermissionState {
    permissions::current()
}

#[tauri::command]
pub fn open_permission_settings(kind: String) -> Result<(), String> {
    permissions::open_settings(&kind).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn request_screen_permission() -> bool {
    permissions::request_screen_access()
}

#[tauri::command]
pub fn reset_permissions(app: AppHandle) -> Result<(), String> {
    permissions::reset(&app.config().identifier).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn get_host_status(state: State<'_, AppState>) -> HostStatus {
    let running = state.host.lock().as_ref().map(|host| host.status());
    if let Some(status) = running {
        return status;
    }
    let settings = state.settings.read().clone();
    host::stopped_status(&settings)
}

#[tauri::command]
pub async fn start_host(app: AppHandle, state: State<'_, AppState>) -> Result<HostStatus, String> {
    if let Some(host) = state.host.lock().as_ref() {
        return Ok(host.status());
    }

    let settings = state.settings.read().clone();
    let handle = host::start(app.clone(), settings)
        .await
        .map_err(|err| format!("启动被控端失败：{err}"))?;
    let status = handle.status();

    {
        let mut guard = state.host.lock();
        if guard.is_some() {
            drop(guard);
            handle.stop();
            return Err("被控端已在运行".to_string());
        }
        *guard = Some(handle);
    }

    let _ = app.emit("host-status", status.clone());
    Ok(status)
}

#[tauri::command]
pub fn stop_host(app: AppHandle, state: State<'_, AppState>) -> HostStatus {
    let handle = state.host.lock().take();
    if let Some(handle) = handle {
        handle.stop();
    }

    let settings = state.settings.read().clone();
    let status = host::stopped_status(&settings);
    let _ = app.emit("host-status", status.clone());
    status
}

#[tauri::command]
pub fn set_host_monitor(
    app: AppHandle,
    state: State<'_, AppState>,
    monitor_id: Option<u32>,
) -> Result<HostStatus, String> {
    {
        let mut settings = state.settings.read().clone();
        settings.preferred_monitor = monitor_id;
        if let Err(err) = settings.save() {
            log::warn!("failed to persist monitor selection: {err}");
        }
        *state.settings.write() = settings;
    }

    let status = {
        let guard = state.host.lock();
        match guard.as_ref() {
            Some(host) => {
                host.set_monitor(monitor_id);
                host.status()
            }
            None => {
                let settings = state.settings.read().clone();
                host::stopped_status(&settings)
            }
        }
    };

    let _ = app.emit("host-status", status.clone());
    Ok(status)
}

#[tauri::command]
pub fn start_discovery(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<DiscoveredDevice>, String> {
    let mut guard = state.discovery.lock();
    if let Some(handle) = guard.as_ref() {
        return Ok(handle.devices.read().clone());
    }

    let own_device_id = state.settings.read().device_id.clone();
    let (handle, initial) =
        discovery::start(app, own_device_id).map_err(|err| format!("启动局域网发现失败：{err}"))?;
    *guard = Some(handle);
    Ok(initial)
}

#[tauri::command]
pub fn stop_discovery(app: AppHandle, state: State<'_, AppState>) {
    let handle = state.discovery.lock().take();
    if let Some(handle) = handle {
        handle.stop();
    }
    let _ = app.emit("discovery-devices", Vec::<DiscoveredDevice>::new());
}

#[tauri::command]
pub fn get_viewer_state(state: State<'_, AppState>) -> ConnectionState {
    viewer::current_state(&state)
}

struct ConnectingGuard<'a>(&'a AtomicBool);

impl Drop for ConnectingGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

#[tauri::command]
pub async fn connect_to_host(
    app: AppHandle,
    state: State<'_, AppState>,
    addresses: Vec<String>,
    pin: String,
) -> Result<ViewerInfo, String> {
    let pin = pin.trim().to_string();
    if pin.len() != 6 || !pin.chars().all(|character| character.is_ascii_digit()) {
        return Err("PIN 必须是 6 位数字".to_string());
    }

    if viewer::is_connected(&state) {
        return Err("已经连接到一台设备，请先断开".to_string());
    }

    if state.viewer_connecting.swap(true, Ordering::SeqCst) {
        return Err("正在连接另一台设备，请稍候".to_string());
    }
    let _connecting = ConnectingGuard(&state.viewer_connecting);

    let settings = state.settings.read().clone();
    let handle = viewer::connect(
        app.clone(),
        &addresses,
        &pin,
        settings.device_name,
        settings.device_id,
    )
    .await
    .map_err(|err| err.to_string())?;

    let info = handle.info.clone();
    {
        let mut guard = state.viewer.lock();
        if guard.is_some() {
            handle.stop();
            return Err("已经连接到一台设备，请先断开".to_string());
        }
        *guard = Some(handle);
    }

    // If the session died immediately after the handshake, don't leave a dead
    // handle in state while the UI thinks it is connected.
    let dead = {
        let guard = state.viewer.lock();
        guard
            .as_ref()
            .map(|handle| handle.out_tx.is_closed())
            .unwrap_or(false)
    };
    if dead {
        if let Some(handle) = state.viewer.lock().take() {
            handle.stop();
        }
        return Err("连接已断开，请重试".to_string());
    }

    viewer::mark_connected(&app, &info);
    Ok(info)
}

#[tauri::command]
pub fn disconnect_viewer(app: AppHandle, state: State<'_, AppState>) {
    viewer::disconnect(&app, &state);
}

#[tauri::command]
pub fn viewer_send_input(state: State<'_, AppState>, event: InputEvent) -> Result<(), String> {
    let guard = state.viewer.lock();
    let Some(handle) = guard.as_ref() else {
        return Err("当前没有远程连接".to_string());
    };

    let _ = handle.out_tx.try_send(ViewerOutbound::Input(event));
    Ok(())
}
