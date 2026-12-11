// SPDX-License-Identifier: MIT OR Apache-2.0

import { useEffect, useMemo, useRef, useState } from "react";
import type {
  ConnectionState,
  DiscoveredDevice,
  SystemInfo,
  VideoInfoPayload,
  ViewerInfo,
} from "../types";
import { osLabel } from "../lib/format";
import { RemoteStage } from "./RemoteStage";
import {
  AlertIcon,
  AppleIcon,
  ArrowRightIcon,
  BroadcastIcon,
  ChevronRightIcon,
  LockIcon,
  RefreshIcon,
  SpinnerIcon,
  WifiIcon,
  WindowsIcon,
} from "./Icons";

interface Props {
  system: SystemInfo | null;
  devices: DiscoveredDevice[];
  connection: ConnectionState;
  viewer: ViewerInfo | null;
  latency: number | null;
  videoInfo: VideoInfoPayload | null;
  onConnect: (addresses: string[], pin: string) => Promise<void>;
  onDisconnect: () => void;
  onRefreshDiscovery: () => void;
  onNotice: (level: "info" | "warning" | "error", message: string) => void;
}

export function ViewerPanel({
  system,
  devices,
  connection,
  viewer,
  latency,
  videoInfo,
  onConnect,
  onDisconnect,
  onRefreshDiscovery,
  onNotice,
}: Props) {
  const [selected, setSelected] = useState<DiscoveredDevice | null>(null);
  const [pin, setPin] = useState("");
  const [manualAddress, setManualAddress] = useState("");
  const [manualPin, setManualPin] = useState("");

  const connecting = connection.phase === "connecting";
  const modalOpen = selected !== null;
  const pinInputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    if (!modalOpen) return;
    pinInputRef.current?.focus();

    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !connecting) setSelected(null);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [modalOpen, connecting]);

  const manualAddressHint = useMemo(() => {
    const address = system?.addresses[0];
    return address
      ? `例如本机是 ${address}；填写另一台电脑的地址`
      : "格式：192.168.1.23 或 192.168.1.23:45871";
  }, [system?.addresses]);

  if (viewer) {
    return (
      <RemoteStage
        info={viewer}
        latency={latency}
        videoInfo={videoInfo}
        localPlatform={system?.platform ?? ""}
        onDisconnect={onDisconnect}
      />
    );
  }

  const submitDiscovery = async () => {
    if (!selected) return;
    if (!/^\d{6}$/.test(pin)) {
      onNotice("warning", "请输入被控端显示的 6 位 PIN");
      return;
    }
    const addresses =
      selected.addresses.length > 0
        ? selected.addresses.map((address) => `${address}:${selected.port}`)
        : [`${selected.host}:${selected.port}`];
    await onConnect(addresses, pin);
  };

  const submitManual = async () => {
    const address = manualAddress.trim();
    if (!address) {
      onNotice("warning", "请输入被控端的 IP 地址");
      return;
    }
    if (!/^\d{6}$/.test(manualPin)) {
      onNotice("warning", "请输入 6 位 PIN");
      return;
    }
    await onConnect([address], manualPin);
  };

  return (
    <div className="panel">
      <header className="panel-head">
        <div className="panel-head-copy">
          <span className="eyebrow">VIEWER · 控制端</span>
          <h2>控制局域网内的另一台电脑</h2>
          <p>发现同一网络中被控端后连接，输入对方屏幕上的 PIN 即可开始操作。</p>
        </div>
        <button className="btn btn-ghost" onClick={onRefreshDiscovery} disabled={connecting}>
          <RefreshIcon size={16} />
          重新扫描
        </button>
      </header>

      {connection.phase === "error" && !modalOpen && (
        <div className="banner banner-error">
          <AlertIcon size={16} />
          <span>{connection.message || "连接失败"}</span>
        </div>
      )}

      <div className="viewer-layout">
        <section className="card discovery-card">
          <div className="card-head">
            <div className="card-head-main">
              <span className="card-icon">
                <BroadcastIcon size={20} />
              </span>
              <div>
                <h3>附近的设备</h3>
                <p>通过 mDNS 自动发现同一局域网中的 Sys2Sys。</p>
              </div>
            </div>
            <span className="scan-pill">
              <i /> 扫描中
            </span>
          </div>

          {devices.length === 0 ? (
            <div className="empty-discovery">
              <div className="radar">
                <span className="radar-ring r1" />
                <span className="radar-ring r2" />
                <span className="radar-ring r3" />
                <BroadcastIcon size={26} />
              </div>
              <strong>暂未发现可用设备</strong>
              <p>请确认另一台电脑已开启“被控端”，且两台设备连接同一个 Wi-Fi 或有线网络。</p>
              <ul>
                <li>被控端首次启动时可能弹出防火墙提示，请允许专用网络。</li>
                <li>部分路由器会隔离无线客户端，此时可改用网线或手动地址。</li>
                <li>也可以直接在右侧输入对方 IP 与 PIN 连接。</li>
              </ul>
            </div>
          ) : (
            <div className="device-list">
              {devices.map((device) => (
                <button
                  key={device.id}
                  className="device-row"
                  onClick={() => {
                    setSelected(device);
                    setPin("");
                  }}
                >
                  <span className="device-os">
                    {device.os === "macos" ? <AppleIcon size={21} /> : <WindowsIcon size={21} />}
                  </span>
                  <span className="device-copy">
                    <strong>{device.name}</strong>
                    <span>
                      {osLabel(device.os)} · {device.host}:{device.port}
                    </span>
                  </span>
                  <span className="device-cta">
                    连接 <ChevronRightIcon size={16} />
                  </span>
                </button>
              ))}
            </div>
          )}
        </section>

        <section className="card manual-card">
          <div className="card-head">
            <div className="card-head-main">
              <span className="card-icon">
                <WifiIcon size={20} />
              </span>
              <div>
                <h3>手动连接</h3>
                <p>自动发现不可用时，直接填写对方地址。</p>
              </div>
            </div>
          </div>

          <label className="field">
            <span className="field-label">被控端地址</span>
            <input
              value={manualAddress}
              onChange={(e) => setManualAddress(e.target.value)}
              placeholder="192.168.1.23:45871"
              spellCheck={false}
              autoCapitalize="off"
              onKeyDown={(e) => {
                if (e.key === "Enter") void submitManual();
              }}
            />
            <span className="field-hint">{manualAddressHint}</span>
          </label>

          <label className="field">
            <span className="field-label">配对 PIN</span>
            <input
              className="pin-input"
              value={manualPin}
              onChange={(e) => setManualPin(e.target.value.replace(/\D/g, "").slice(0, 6))}
              inputMode="numeric"
              placeholder="000000"
              maxLength={6}
              onKeyDown={(e) => {
                if (e.key === "Enter") void submitManual();
              }}
            />
          </label>

          <button
            className="btn btn-primary btn-block"
            onClick={() => void submitManual()}
            disabled={connecting}
          >
            {connecting ? <SpinnerIcon size={16} /> : <ArrowRightIcon size={16} />}
            {connecting ? "正在连接…" : "连接"}
          </button>

          <div className="manual-note">
            <LockIcon size={14} />
            <span>PIN 与被控端屏幕显示的一致，6 位数字，仅本次共享有效。</span>
          </div>
        </section>
      </div>

      {modalOpen && selected && (
        <div className="modal-backdrop">
          <div className="modal">
            <div className="modal-head">
              <span className="device-os large">
                {selected.os === "macos" ? <AppleIcon size={28} /> : <WindowsIcon size={28} />}
              </span>
              <div>
                <h3>连接到 {selected.name}</h3>
                <p>
                  {osLabel(selected.os)} · {selected.host}:{selected.port}
                </p>
              </div>
            </div>

            <label className="field">
              <span className="field-label">输入被控端屏幕上显示的 6 位 PIN</span>
              <input
                ref={pinInputRef}
                className="pin-input pin-input-large"
                value={pin}
                onChange={(e) => setPin(e.target.value.replace(/\D/g, "").slice(0, 6))}
                inputMode="numeric"
                maxLength={6}
                placeholder="000000"
                onKeyDown={(e) => {
                  if (e.key === "Enter") void submitDiscovery();
                }}
              />
            </label>

            {connection.phase === "error" && (
              <div className="modal-error">
                <AlertIcon size={15} />
                {connection.message || "连接失败，请检查 PIN 与网络"}
              </div>
            )}

            <div className="modal-actions">
              <button
                className="btn btn-ghost"
                onClick={() => setSelected(null)}
                disabled={connecting}
              >
                取消
              </button>
              <button
                className="btn btn-primary"
                onClick={() => void submitDiscovery()}
                disabled={connecting}
              >
                {connecting ? <SpinnerIcon size={16} /> : <ArrowRightIcon size={16} />}
                {connecting ? "正在连接…" : "开始控制"}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
