// SPDX-License-Identifier: MIT OR Apache-2.0

import { useState } from "react";
import type {
  HostStatus,
  MonitorInfo,
  PermissionState,
  QualitySettings,
  Settings,
  SystemInfo,
} from "../types";
import { copyText } from "../lib/clipboard";
import { formatClock, osLabel, platformLabel } from "../lib/format";
import { PermissionCard } from "./PermissionCard";
import { QualityControls } from "./QualityControls";
import {
  AppleIcon,
  BroadcastIcon,
  CheckIcon,
  CopyIcon,
  LockIcon,
  MonitorIcon,
  RefreshIcon,
  SpinnerIcon,
  WifiIcon,
  WindowsIcon,
} from "./Icons";

const PIN_SLOTS = ["pin-0", "pin-1", "pin-2", "pin-3", "pin-4", "pin-5"] as const;

interface Props {
  system: SystemInfo | null;
  settings: Settings | null;
  host: HostStatus | null;
  monitors: MonitorInfo[];
  permissions: PermissionState | null;
  busy: boolean;
  onStart: () => void;
  onStop: () => void;
  onMonitorChange: (id: number | null) => void;
  onQualityChange: (quality: QualitySettings) => void;
  onRefreshPermissions: () => void;
  onOpenPermission: (kind: "accessibility" | "screen_recording") => void;
  onRequestScreenPermission: () => void;
  onResetPermissions: () => void;
  onRefreshMonitors: () => void;
  onNotice: (level: "info" | "warning" | "error", message: string) => void;
}

export function HostPanel({
  system,
  settings,
  host,
  monitors,
  permissions,
  busy,
  onStart,
  onStop,
  onMonitorChange,
  onQualityChange,
  onRefreshPermissions,
  onOpenPermission,
  onRequestScreenPermission,
  onResetPermissions,
  onRefreshMonitors,
  onNotice,
}: Props) {
  const [copied, setCopied] = useState<string | null>(null);
  const running = host?.running ?? false;
  const quality = settings?.quality;

  const copy = async (text: string) => {
    const ok = await copyText(text);
    if (ok) {
      setCopied(text);
      window.setTimeout(() => setCopied((v) => (v === text ? null : v)), 1600);
    } else {
      onNotice("warning", "复制失败，请手动选择文本");
    }
  };

  const isMac = system?.platform === "macos";
  const effectiveMonitor = settings?.preferredMonitor ?? host?.monitorId ?? null;
  const connected = (host?.clients.length ?? 0) > 0;

  return (
    <div className="panel">
      <header className="panel-head">
        <div className="panel-head-copy">
          <span className="eyebrow">HOST · 被控端</span>
          <h2>让另一台电脑控制这台设备</h2>
          <p>开启后设备会通过局域网广播自己。控制端连接时需要输入下方的一次性 PIN。</p>
        </div>
        <button
          className={`btn ${running ? "btn-danger" : "btn-primary"}`}
          onClick={running ? onStop : onStart}
          disabled={busy}
        >
          {busy ? <SpinnerIcon size={16} /> : <BroadcastIcon size={16} />}
          {busy ? "处理中…" : running ? "停止共享" : "开始共享"}
        </button>
      </header>

      {host?.error && (
        <div className="banner banner-warn">
          <WifiIcon size={16} />
          <span>{host.error}</span>
        </div>
      )}

      <PermissionCard
        platform={system?.platform}
        permissions={permissions}
        onRefresh={onRefreshPermissions}
        onOpen={onOpenPermission}
        onRequestScreen={onRequestScreenPermission}
        onReset={onResetPermissions}
      />

      <div className="host-grid">
        <section className={`card pin-card ${running ? "is-live" : ""}`}>
          <div className="card-head">
            <div className="card-head-main">
              <span className="card-icon">
                <LockIcon size={20} />
              </span>
              <div>
                <h3>{running ? (connected ? "控制端已连接" : "等待控制端连接") : "共享未开启"}</h3>
                <p>
                  {running
                    ? connected
                      ? "画面与输入正在传输，可随时停止共享"
                      : "在另一台电脑的“控制端”中输入此 PIN"
                    : "开启共享后会生成 6 位配对 PIN"}
                </p>
              </div>
            </div>
            {running && (
              <span className="live-pill">
                <i /> LIVE
              </span>
            )}
          </div>

          <div className="pin-digits" aria-label="配对 PIN">
            {PIN_SLOTS.map((slot, index) => (
              <span key={slot} className={`pin-digit ${running ? "" : "is-dim"}`}>
                {running && host?.pin ? (host.pin[index] ?? "") : "•"}
              </span>
            ))}
          </div>

          {running ? (
            <>
              <div className="address-list">
                {(host?.addresses ?? []).length === 0 && (
                  <span className="address-chip muted">未检测到 IPv4 地址</span>
                )}
                {(host?.addresses ?? []).map((address) => {
                  const text = `${address}:${host?.port}`;
                  return (
                    <button key={address} className="address-chip" onClick={() => void copy(text)}>
                      {text}
                      {copied === text ? <CheckIcon size={13} /> : <CopyIcon size={13} />}
                    </button>
                  );
                })}
              </div>
              <p className="field-note">
                同一局域网内通常会自动发现；也可以手动输入上面的地址与端口。
              </p>

              <div className="client-block">
                <div className="client-block-head">
                  <span>已连接的设备</span>
                  <span>{host?.clients.length ?? 0} / 1</span>
                </div>
                {host && host.clients.length > 0 ? (
                  host.clients.map((client) => (
                    <div key={client.id} className="client-row">
                      <span className="client-os">
                        {client.os === "macos" ? (
                          <AppleIcon size={17} />
                        ) : (
                          <WindowsIcon size={17} />
                        )}
                      </span>
                      <div className="client-copy">
                        <strong>{client.deviceName}</strong>
                        <span>{client.addr}</span>
                      </div>
                      <span className="client-time">{formatClock(client.connectedAt)}</span>
                    </div>
                  ))
                ) : (
                  <div className="client-empty">
                    <span className="pulse-ring" />
                    等待连接…
                  </div>
                )}
              </div>
            </>
          ) : (
            <div className="pin-stopped">
              <div className="pin-stopped-row">
                <CheckIcon size={15} />{" "}
                {isMac ? "辅助功能与屏幕录制授权后即可开始" : "无需额外权限即可开始"}
              </div>
              <div className="pin-stopped-row">
                <CheckIcon size={15} /> 连接全程 X25519 + ChaCha20-Poly1305 加密
              </div>
              <div className="pin-stopped-row">
                <CheckIcon size={15} /> 每次开启生成新 PIN，错误 5 次自动更换
              </div>
            </div>
          )}
        </section>

        <section className="card display-card">
          <div className="card-head">
            <div className="card-head-main">
              <span className="card-icon">
                <MonitorIcon size={20} />
              </span>
              <div>
                <h3>共享画面与质量</h3>
                <p>画面只发送到已配对的控制端。</p>
              </div>
            </div>
            <button className="icon-btn" onClick={onRefreshMonitors} title="刷新显示器">
              <RefreshIcon size={16} />
            </button>
          </div>

          <label className="field">
            <span className="field-label">共享显示器</span>
            <select
              value={effectiveMonitor ?? "auto"}
              onChange={(e) => {
                const value = e.target.value;
                onMonitorChange(value === "auto" ? null : Number(value));
              }}
            >
              <option value="auto">自动（主显示器）</option>
              {monitors.map((monitor) => (
                <option key={monitor.id} value={monitor.id}>
                  {monitor.name} · {monitor.width}×{monitor.height}
                  {monitor.isPrimary ? " · 主屏" : ""}
                </option>
              ))}
            </select>
          </label>

          {quality && (
            <QualityControls quality={quality} onChange={onQualityChange} disabled={busy} />
          )}

          <div className="display-meta">
            <span>
              <WifiIcon size={14} /> 仅限局域网
            </span>
            <span>
              {osLabel(system?.platform)} · {platformLabel(system?.platform)}
            </span>
          </div>
        </section>
      </div>

      <section className="card security-card">
        <div className="security-icon">
          <LockIcon size={20} />
        </div>
        <div>
          <h3>安全说明</h3>
          <p>
            PIN 只用于首次配对，会话密钥由 X25519 临时密钥协商并经 PIN
            认证，所有控制指令与画面帧都使用 ChaCha20-Poly1305 加密。Sys2Sys 不会连接公网服务器。
          </p>
        </div>
      </section>
    </div>
  );
}
