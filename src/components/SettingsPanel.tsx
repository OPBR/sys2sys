// SPDX-License-Identifier: MIT OR Apache-2.0

import type { QualitySettings, Settings, SystemInfo } from "../types";
import { platformLabel } from "../lib/format";
import { QualityControls } from "./QualityControls";
import { GearIcon, LockIcon, MonitorIcon, ShieldIcon } from "./Icons";

interface Props {
  system: SystemInfo | null;
  settings: Settings | null;
  onPatch: (patch: Partial<Settings>) => void;
}

export function SettingsPanel({ system, settings, onPatch }: Props) {
  if (!settings) {
    return (
      <div className="panel">
        <header className="panel-head">
          <div className="panel-head-copy">
            <span className="eyebrow">SETTINGS · 设置</span>
            <h2>应用设置</h2>
          </div>
        </header>
        <div className="card">正在读取配置…</div>
      </div>
    );
  }

  const changeQuality = (quality: QualitySettings) => onPatch({ quality });

  return (
    <div className="panel">
      <header className="panel-head">
        <div className="panel-head-copy">
          <span className="eyebrow">SETTINGS · 设置</span>
          <h2>应用设置</h2>
          <p>设置会自动保存到本机，画质参数会立即应用到正在共享的会话。</p>
        </div>
      </header>

      <div className="settings-grid">
        <section className="card">
          <div className="card-head">
            <div className="card-head-main">
              <span className="card-icon">
                <GearIcon size={20} />
              </span>
              <div>
                <h3>本机</h3>
                <p>名称会显示在另一台设备的发现列表与连接横幅中。</p>
              </div>
            </div>
          </div>

          <label className="field">
            <span className="field-label">设备名称</span>
            <input
              value={settings.deviceName}
              maxLength={40}
              onChange={(e) => onPatch({ deviceName: e.target.value })}
              placeholder="我的 MacBook Pro"
            />
            <span className="field-hint">
              系统：{platformLabel(system?.platform)} · 主机名：{system?.hostname || "—"}
            </span>
          </label>

          <label className="field">
            <span className="field-label">监听端口</span>
            <input
              value={settings.hostPort}
              inputMode="numeric"
              onChange={(e) => {
                const value = Number(e.target.value.replace(/\D/g, "").slice(0, 5));
                if (value >= 1024 && value <= 65535) onPatch({ hostPort: value });
              }}
            />
            <span className="field-hint">修改端口后需要停止并重新开启被控端；默认 45871。</span>
          </label>

          <div className="id-row">
            <span>设备 ID</span>
            <code>{settings.deviceId.slice(0, 8).toUpperCase()}</code>
          </div>
        </section>

        <section className="card">
          <div className="card-head">
            <div className="card-head-main">
              <span className="card-icon">
                <MonitorIcon size={20} />
              </span>
              <div>
                <h3>默认画质</h3>
                <p>作为被控端时使用的采集与编码参数。</p>
              </div>
            </div>
          </div>
          <QualityControls quality={settings.quality} onChange={changeQuality} />
        </section>
      </div>

      <section className="card security-card">
        <div className="security-icon">
          <ShieldIcon size={20} />
        </div>
        <div>
          <h3>安全模型</h3>
          <ul className="security-list">
            <li>
              <LockIcon size={14} /> 配对使用 6 位一次性 PIN 认证临时 X25519
              公钥，抵御同网段的中间人攻击。
            </li>
            <li>
              <LockIcon size={14} /> 会话使用 HKDF-SHA256 派生密钥，ChaCha20-Poly1305
              加密并认证每一帧。
            </li>
            <li>
              <LockIcon size={14} /> 不依赖云服务、不上传画面，所有流量仅在本机与对端之间。
            </li>
            <li>
              <LockIcon size={14} /> 连接只允许一台控制端；连续 5 次 PIN 错误会自动更换 PIN。
            </li>
          </ul>
        </div>
      </section>

      <section className="card about-card">
        <div>
          <h3>
            Sys2Sys <span className="version">v{system?.appVersion || "0.1.0"}</span>
          </h3>
          <p>局域网 Windows ↔ macOS 双向远程控制。Tauri 2 + React + Vite + Rust。</p>
        </div>
        <div className="about-tech">
          <span>Tauri 2</span>
          <span>React 19</span>
          <span>Vite 7</span>
          <span>X25519</span>
          <span>ChaCha20-Poly1305</span>
        </div>
      </section>
    </div>
  );
}
