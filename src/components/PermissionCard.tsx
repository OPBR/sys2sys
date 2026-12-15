// SPDX-License-Identifier: MIT OR Apache-2.0

import { useState } from "react";
import type { PermissionState } from "../types";
import { AlertIcon, CheckIcon, RefreshIcon, ShieldIcon, SpinnerIcon, WifiIcon } from "./Icons";

interface Props {
  platform?: string;
  permissions: PermissionState | null;
  onRefresh: () => void;
  onOpen: (kind: "accessibility" | "screen_recording") => void;
  onRequestScreen: () => void;
  onReset: () => void;
}

function Status({ granted }: { granted: boolean }) {
  return (
    <span className={`status-chip ${granted ? "is-ok" : "is-warn"}`}>
      {granted ? <CheckIcon size={13} /> : <AlertIcon size={13} />}
      {granted ? "已授权" : "待授权"}
    </span>
  );
}

export function PermissionCard({
  platform,
  permissions,
  onRefresh,
  onOpen,
  onRequestScreen,
  onReset,
}: Props) {
  const [confirmReset, setConfirmReset] = useState(false);
  const isMac = platform === "macos";

  const handleReset = () => {
    if (confirmReset) {
      setConfirmReset(false);
      onReset();
      return;
    }
    setConfirmReset(true);
    window.setTimeout(() => setConfirmReset(false), 5000);
  };

  if (!isMac) {
    return (
      <section className="card permission-card">
        <div className="card-head">
          <div className="card-head-main">
            <span className="card-icon">
              <ShieldIcon size={20} />
            </span>
            <div>
              <h3>系统权限</h3>
              <p>当前平台无需额外辅助功能授权。</p>
            </div>
          </div>
        </div>
        <div className="permission-rows">
          <div className="permission-row">
            <span className="permission-icon ok">
              <CheckIcon size={16} />
            </span>
            <div className="permission-copy">
              <strong>输入与画面捕获</strong>
              <span>Windows 下直接可用；首次启动时请允许防火墙访问“专用网络”。</span>
            </div>
            <Status granted />
          </div>
          <div className="permission-row">
            <span className="permission-icon">
              <WifiIcon size={16} />
            </span>
            <div className="permission-copy">
              <strong>局域网发现</strong>
              <span>若另一台设备搜不到本机，可手动输入本机 IP 与端口。</span>
            </div>
          </div>
        </div>
      </section>
    );
  }

  const loading = permissions === null;

  return (
    <section className="card permission-card">
      <div className="card-head">
        <div className="card-head-main">
          <span className="card-icon">
            <ShieldIcon size={20} />
          </span>
          <div>
            <h3>macOS 权限</h3>
            <p>远程控制需要以下两项系统授权，授权后请重启应用。</p>
          </div>
        </div>
        <button className="icon-btn" onClick={onRefresh} title="重新检查">
          <RefreshIcon size={16} />
        </button>
      </div>

      {loading ? (
        <div className="permission-loading">
          <SpinnerIcon size={16} /> 正在检查权限…
        </div>
      ) : (
        <div className="permission-rows">
          <div className="permission-row">
            <span className={`permission-icon ${permissions.accessibility ? "ok" : "warn"}`}>
              {permissions.accessibility ? <CheckIcon size={16} /> : <AlertIcon size={16} />}
            </span>
            <div className="permission-copy">
              <strong>
                辅助功能 <em>输入控制</em>
              </strong>
              <span>用于把控制端的鼠标、键盘事件注入本机。</span>
            </div>
            <Status granted={permissions.accessibility} />
            <button className="btn btn-ghost btn-sm" onClick={() => onOpen("accessibility")}>
              打开设置
            </button>
          </div>

          <div className="permission-row">
            <span className={`permission-icon ${permissions.screenRecording ? "ok" : "warn"}`}>
              {permissions.screenRecording ? <CheckIcon size={16} /> : <AlertIcon size={16} />}
            </span>
            <div className="permission-copy">
              <strong>
                屏幕录制 <em>画面共享</em>
              </strong>
              <span>用于抓取屏幕并发送给控制端。</span>
            </div>
            <Status granted={permissions.screenRecording} />
            {!permissions.screenRecording && (
              <button className="btn btn-ghost btn-sm" onClick={onRequestScreen}>
                请求授权
              </button>
            )}
            <button className="btn btn-ghost btn-sm" onClick={() => onOpen("screen_recording")}>
              打开设置
            </button>
          </div>
        </div>
      )}

      <div className="permission-reset">
        <span>
          升级或重装后权限仍不生效？先清除本应用的旧授权记录，再到系统设置重新添加 Sys2Sys。
        </span>
        <button
          className={`btn btn-sm ${confirmReset ? "btn-danger" : "btn-ghost"}`}
          onClick={handleReset}
        >
          {confirmReset ? "确认清除" : "重置权限"}
        </button>
      </div>
    </section>
  );
}
