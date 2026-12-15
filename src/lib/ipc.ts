// SPDX-License-Identifier: MIT OR Apache-2.0

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  ConnectionState,
  DiscoveredDevice,
  HostStatus,
  InputEvent,
  MonitorInfo,
  PermissionState,
  Settings,
  SystemInfo,
  ViewerInfo,
} from "../types";

export function on<T>(event: string, handler: (payload: T) => void): Promise<UnlistenFn> {
  return listen<T>(event, (e) => handler(e.payload));
}

export const api = {
  systemInfo: () => invoke<SystemInfo>("get_system_info"),
  getSettings: () => invoke<Settings>("get_settings"),
  updateSettings: (settings: Settings) => invoke<Settings>("update_settings", { settings }),
  listMonitors: () => invoke<MonitorInfo[]>("list_monitors"),
  checkPermissions: () => invoke<PermissionState>("check_permissions"),
  openPermissionSettings: (kind: "accessibility" | "screen_recording") =>
    invoke<void>("open_permission_settings", { kind }),
  requestScreenPermission: () => invoke<boolean>("request_screen_permission"),
  resetPermissions: () => invoke<void>("reset_permissions"),

  getHostStatus: () => invoke<HostStatus>("get_host_status"),
  startHost: () => invoke<HostStatus>("start_host"),
  stopHost: () => invoke<HostStatus>("stop_host"),
  setHostMonitor: (monitorId: number | null) =>
    invoke<HostStatus>("set_host_monitor", { monitorId }),

  startDiscovery: () => invoke<DiscoveredDevice[]>("start_discovery"),
  stopDiscovery: () => invoke<void>("stop_discovery"),

  getViewerState: () => invoke<ConnectionState>("get_viewer_state"),
  connect: (addresses: string[], pin: string) =>
    invoke<ViewerInfo>("connect_to_host", { addresses, pin }),
  disconnect: () => invoke<void>("disconnect_viewer"),
  sendInput: (event: InputEvent) => invoke<void>("viewer_send_input", { event }),
};
