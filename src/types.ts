// SPDX-License-Identifier: MIT OR Apache-2.0

export type Platform = "macos" | "windows" | "linux" | string;

export interface SystemInfo {
  deviceName: string;
  deviceId: string;
  platform: Platform;
  hostname: string;
  addresses: string[];
  appVersion: string;
}

export interface QualitySettings {
  fps: number;
  maxWidth: number;
  jpegQuality: number;
}

export interface Settings {
  deviceName: string;
  deviceId: string;
  hostPort: number;
  quality: QualitySettings;
  preferredMonitor: number | null;
}

export interface MonitorInfo {
  id: number;
  name: string;
  x: number;
  y: number;
  width: number;
  height: number;
  scaleFactor: number;
  isPrimary: boolean;
}

export interface PermissionState {
  platform: string;
  accessibility: boolean;
  screenRecording: boolean;
}

export interface HostClient {
  id: string;
  deviceName: string;
  addr: string;
  os: string;
  connectedAt: number;
}

export interface HostStatus {
  running: boolean;
  pin: string | null;
  port: number;
  addresses: string[];
  deviceName: string;
  monitorId: number | null;
  monitorName: string | null;
  clients: HostClient[];
  error: string | null;
}

export interface DiscoveredDevice {
  id: string;
  name: string;
  host: string;
  port: number;
  os: string;
  version: string;
  addresses: string[];
  fullname: string;
}

export type ViewerPhase = "idle" | "connecting" | "connected" | "error";

export interface ViewerInfo {
  hostName: string;
  hostOs: string;
  addr: string;
  connectedAt: number;
  monitorName: string;
  width: number;
  height: number;
  streamPort: number;
}

export interface ConnectionState {
  phase: ViewerPhase;
  message?: string;
  info?: ViewerInfo | null;
}

export interface FramePayload {
  seq: number;
  data: string;
}

export interface LatencyPayload {
  rttMs: number;
}

export interface VideoInfoPayload {
  width: number;
  height: number;
  monitorName: string;
}

export interface NoticePayload {
  level: "info" | "warning" | "error";
  message: string;
}

export type InputEvent =
  | { kind: "mouse_move"; x: number; y: number }
  | { kind: "mouse_button"; button: number; pressed: boolean }
  | { kind: "wheel"; dx: number; dy: number }
  | {
      kind: "key";
      code: string;
      key: string;
      pressed: boolean;
      modifiers: number;
    }
  | { kind: "key_release_all" };
