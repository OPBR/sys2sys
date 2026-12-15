// SPDX-License-Identifier: MIT OR Apache-2.0

import { useCallback, useEffect, useRef, useState } from "react";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { api, on } from "./lib/ipc";
import { errorText, platformLabel } from "./lib/format";
import { frameBus } from "./lib/frames";
import { useDiscovery, usePermissions } from "./hooks/useHostTools";
import type {
  ConnectionState,
  FramePayload,
  HostStatus,
  LatencyPayload,
  MonitorInfo,
  NoticePayload,
  QualitySettings,
  Settings,
  SystemInfo,
  VideoInfoPayload,
  ViewerInfo,
} from "./types";
import { HostPanel } from "./components/HostPanel";
import { SettingsPanel } from "./components/SettingsPanel";
import { ViewerPanel } from "./components/ViewerPanel";
import { Toast } from "./components/Toast";
import {
  AppleIcon,
  BroadcastIcon,
  CursorIcon,
  GearIcon,
  LockIcon,
  LogoMark,
  SpinnerIcon,
  WifiIcon,
  WindowsIcon,
} from "./components/Icons";

type Tab = "host" | "viewer" | "settings";

const RECONNECT_LIMIT = 5;
const RECONNECT_DELAY_MS = 2000;

/**
 * Errors that mean retrying with the same PIN cannot work. Everything else
 * (host asleep, Wi-Fi blip, connection reset, host busy with the old session)
 * is worth a few automatic attempts.
 */
function isTransientDisconnect(message?: string) {
  if (!message) return true;
  return !/PIN|协议版本|身份校验|请输入|已经连接|正在连接/.test(message);
}

const TAB_META: Record<Tab, { title: string; subtitle: string }> = {
  host: { title: "被控端", subtitle: "让其他设备控制本机" },
  viewer: { title: "控制端", subtitle: "控制局域网内的设备" },
  settings: { title: "设置", subtitle: "设备与画质" },
};

export default function App() {
  const [tab, setTab] = useState<Tab>("host");
  const [system, setSystem] = useState<SystemInfo | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [host, setHost] = useState<HostStatus | null>(null);
  const [monitors, setMonitors] = useState<MonitorInfo[]>([]);
  const [connection, setConnection] = useState<ConnectionState>({ phase: "idle" });
  const [viewer, setViewer] = useState<ViewerInfo | null>(null);
  const [latency, setLatency] = useState<number | null>(null);
  const [videoInfo, setVideoInfo] = useState<VideoInfoPayload | null>(null);
  const [notice, setNotice] = useState<(NoticePayload & { id: number }) | null>(null);
  const [busy, setBusy] = useState(false);
  const [booted, setBooted] = useState(false);
  const [discoveryKey, setDiscoveryKey] = useState(0);

  const noticeTimer = useRef<number | null>(null);
  const lastConnect = useRef<{ addresses: string[]; pin: string } | null>(null);
  const manualDisconnect = useRef(false);
  const wasConnected = useRef(false);
  const retryTimer = useRef<number | null>(null);
  const retryAttempt = useRef(0);
  const retrying = useRef(false);
  const connectedAt = useRef(0);

  const pushNotice = useCallback((level: NoticePayload["level"], message: string) => {
    setNotice({ level, message, id: Date.now() });
    if (noticeTimer.current) window.clearTimeout(noticeTimer.current);
    noticeTimer.current = window.setTimeout(() => setNotice(null), 4800);
  }, []);

  useEffect(
    () => () => {
      if (noticeTimer.current) window.clearTimeout(noticeTimer.current);
    },
    [],
  );

  // Re-establish a session after a transient drop (host asleep, Wi-Fi blip,
  // the host briefly still thinking the old socket is alive). This is a no-op
  // after an intentional disconnect or a PIN/protocol error.
  const scheduleReconnect = useCallback<() => void>(
    function scheduleReconnect() {
      if (!lastConnect.current || manualDisconnect.current) return;
      if (retryTimer.current !== null || retrying.current) return;
      if (retryAttempt.current >= RECONNECT_LIMIT) {
        pushNotice("error", "连接已断开，自动重连失败");
        return;
      }

      retryAttempt.current += 1;
      const attempt = retryAttempt.current;
      pushNotice("warning", `连接中断，正在重连（${attempt}/${RECONNECT_LIMIT}）…`);

      retryTimer.current = window.setTimeout(() => {
        retryTimer.current = null;
        const target = lastConnect.current;
        if (!target || manualDisconnect.current) return;

        retrying.current = true;
        setConnection({ phase: "connecting" });
        void api
          .connect(target.addresses, target.pin)
          .then((info) => {
            retrying.current = false;
            if (manualDisconnect.current) {
              void api.disconnect();
              return;
            }
            setViewer(info);
            setVideoInfo(null);
            setLatency(null);
            setConnection({ phase: "connected", info });
            wasConnected.current = true;
            connectedAt.current = Date.now();
            pushNotice("info", `已重新连接到 ${info.hostName}`);
          })
          .catch((err) => {
            retrying.current = false;
            const message = errorText(err);
            if (manualDisconnect.current || !isTransientDisconnect(message)) {
              setConnection({ phase: "error", message });
              pushNotice("error", `重连失败：${message}`);
              return;
            }
            if (retryAttempt.current >= RECONNECT_LIMIT) {
              setConnection({ phase: "error", message });
              pushNotice("error", `重连失败：${message}`);
              return;
            }
            scheduleReconnect();
          });
      }, RECONNECT_DELAY_MS);
    },
    [pushNotice],
  );

  useEffect(
    () => () => {
      if (retryTimer.current !== null) window.clearTimeout(retryTimer.current);
    },
    [],
  );

  const { permissions, refresh: refreshPermissions } = usePermissions(
    tab === "host" || (host?.running ?? false),
  );
  const devices = useDiscovery(tab === "viewer" && !viewer, discoveryKey);

  useEffect(() => {
    let cancelled = false;
    void (async () => {
      const [sysResult, settingsResult, hostResult, monitorsResult, viewerResult] =
        await Promise.allSettled([
          api.systemInfo(),
          api.getSettings(),
          api.getHostStatus(),
          api.listMonitors(),
          api.getViewerState(),
        ]);
      if (cancelled) return;

      const failures: string[] = [];
      if (sysResult.status === "fulfilled") setSystem(sysResult.value);
      else failures.push(errorText(sysResult.reason));

      if (settingsResult.status === "fulfilled") setSettings(settingsResult.value);
      else failures.push(errorText(settingsResult.reason));

      if (hostResult.status === "fulfilled") setHost(hostResult.value);
      else failures.push(errorText(hostResult.reason));

      if (monitorsResult.status === "fulfilled") setMonitors(monitorsResult.value);

      if (viewerResult.status === "fulfilled") {
        const viewerState = viewerResult.value;
        if (viewerState.phase === "connected" && viewerState.info) {
          setViewer(viewerState.info);
          setConnection(viewerState);
          setTab("viewer");
        }
      }

      if (failures.length > 0) {
        pushNotice("warning", `部分初始化失败：${failures[0]}`);
      }
      setBooted(true);
    })();
    return () => {
      cancelled = true;
    };
  }, [pushNotice]);

  useEffect(() => {
    let disposed = false;
    const unlisteners: UnlistenFn[] = [];
    void (async () => {
      try {
        const registered = await Promise.all([
          on<HostStatus>("host-status", (status) => setHost(status)),
          on<ConnectionState>("viewer-status", (state) => {
            setConnection(state);
            if (state.phase === "connected" && state.info) {
              setViewer(state.info);
              setLatency(null);
              wasConnected.current = true;
              connectedAt.current = Date.now();
              if (retryTimer.current !== null) {
                window.clearTimeout(retryTimer.current);
                retryTimer.current = null;
              }
            } else if (state.phase === "idle" || state.phase === "error") {
              setViewer(null);
              if (state.phase === "idle") {
                wasConnected.current = false;
                connectedAt.current = 0;
              } else if (wasConnected.current && !manualDisconnect.current) {
                // A session that lasted a while resets the retry budget;
                // connect/drop loops keep consuming it so they cannot spin
                // forever.
                if (connectedAt.current > 0 && Date.now() - connectedAt.current > 30_000) {
                  retryAttempt.current = 0;
                }
                scheduleReconnect();
              }
            }
          }),
          on<FramePayload>("viewer-frame", (frame) => frameBus.push(frame)),
          on<LatencyPayload>("viewer-latency", (payload) => setLatency(payload.rttMs)),
          on<VideoInfoPayload>("viewer-video-info", (info) => setVideoInfo(info)),
          on<NoticePayload>("app-notice", (payload) => pushNotice(payload.level, payload.message)),
        ]);
        if (disposed) registered.forEach((unlisten) => unlisten());
        else unlisteners.push(...registered);
      } catch (err) {
        pushNotice("error", `事件监听失败：${errorText(err)}`);
      }
    })();
    return () => {
      disposed = true;
      for (const unlisten of unlisteners) unlisten();
    };
  }, [pushNotice, scheduleReconnect]);

  // Persist settings shortly after the user stops dragging a slider.
  const skipFirstPersist = useRef(true);
  useEffect(() => {
    if (!settings) return;
    if (skipFirstPersist.current) {
      skipFirstPersist.current = false;
      return;
    }
    const timer = window.setTimeout(() => {
      void api.updateSettings(settings).catch((err) => {
        pushNotice("warning", `设置保存失败：${errorText(err)}`);
      });
    }, 350);
    return () => window.clearTimeout(timer);
  }, [settings, pushNotice]);

  const startHost = async () => {
    setBusy(true);
    try {
      const status = await api.startHost();
      setHost(status);
      void refreshMonitors();
      if (status.error) pushNotice("warning", status.error);
      else pushNotice("info", "被控端已开启，等待控制端连接");
    } catch (err) {
      pushNotice("error", errorText(err));
    } finally {
      setBusy(false);
    }
  };

  const stopHost = async () => {
    setBusy(true);
    try {
      const status = await api.stopHost();
      setHost(status);
      pushNotice("info", "已停止共享");
    } catch (err) {
      pushNotice("error", errorText(err));
    } finally {
      setBusy(false);
    }
  };

  const changeMonitor = async (monitorId: number | null) => {
    setSettings((current) => (current ? { ...current, preferredMonitor: monitorId } : current));
    try {
      const status = await api.setHostMonitor(monitorId);
      setHost(status);
    } catch (err) {
      pushNotice("warning", errorText(err));
    }
  };

  const changeQuality = (quality: QualitySettings) => {
    setSettings((current) => (current ? { ...current, quality } : current));
  };

  const connect = async (addresses: string[], pin: string) => {
    manualDisconnect.current = false;
    wasConnected.current = false;
    retryAttempt.current = 0;
    connectedAt.current = 0;
    if (retryTimer.current !== null) {
      window.clearTimeout(retryTimer.current);
      retryTimer.current = null;
    }

    setConnection({ phase: "connecting" });
    try {
      const info = await api.connect(addresses, pin);
      lastConnect.current = { addresses, pin };
      wasConnected.current = true;
      connectedAt.current = Date.now();
      setViewer(info);
      setVideoInfo(null);
      setLatency(null);
      setConnection({ phase: "connected", info });
      pushNotice("info", `已连接到 ${info.hostName}`);
    } catch (err) {
      setConnection({ phase: "error", message: errorText(err) });
    }
  };

  const disconnect = async () => {
    manualDisconnect.current = true;
    wasConnected.current = false;
    retryAttempt.current = 0;
    connectedAt.current = 0;
    lastConnect.current = null;
    if (retryTimer.current !== null) {
      window.clearTimeout(retryTimer.current);
      retryTimer.current = null;
    }
    try {
      await api.disconnect();
    } catch {
      /* ignore */
    }
    setViewer(null);
    setVideoInfo(null);
    setLatency(null);
    setConnection({ phase: "idle" });
  };

  const openPermission = async (kind: "accessibility" | "screen_recording") => {
    try {
      await api.openPermissionSettings(kind);
      pushNotice("info", "已打开系统设置，授权后请重启 Sys2Sys");
    } catch (err) {
      pushNotice("warning", errorText(err));
    }
  };

  const requestScreenPermission = async () => {
    try {
      const granted = await api.requestScreenPermission();
      if (granted) {
        pushNotice("info", "已获得屏幕录制权限，如画面仍为空白请重启应用");
      } else {
        pushNotice("warning", "请在系统设置中允许 Sys2Sys 录制屏幕，然后重启应用");
      }
      await refreshPermissions();
    } catch (err) {
      pushNotice("warning", errorText(err));
    }
  };

  const resetPermissions = async () => {
    try {
      await api.resetPermissions();
      await refreshPermissions();
      pushNotice("warning", "已清除旧权限记录，请在系统设置中重新添加 Sys2Sys，然后重启应用");
    } catch (err) {
      pushNotice("error", `重置权限失败：${errorText(err)}`);
    }
  };

  const refreshMonitors = async () => {
    try {
      setMonitors(await api.listMonitors());
    } catch (err) {
      pushNotice("warning", `读取显示器失败：${errorText(err)}`);
    }
  };

  const patchSettings = (patch: Partial<Settings>) => {
    setSettings((current) => (current ? { ...current, ...patch } : current));
    if (patch.deviceName !== undefined) {
      setSystem((current) =>
        current ? { ...current, deviceName: patch.deviceName ?? current.deviceName } : current,
      );
    }
  };

  const platform = system?.platform;
  const running = host?.running ?? false;
  const hasStage = tab === "viewer" && viewer !== null;

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand">
          <LogoMark size={38} />
          <div className="brand-copy">
            <h1>Sys2Sys</h1>
            <span>局域网跨屏控制</span>
          </div>
        </div>

        <div className="device-card">
          <div className="device-card-top">
            <span className={`os-badge ${platform === "macos" ? "is-mac" : "is-win"}`}>
              {platform === "macos" ? <AppleIcon size={20} /> : <WindowsIcon size={20} />}
            </span>
            <div className="device-name">
              <strong>{system?.deviceName || "正在读取设备…"}</strong>
              <span>{system ? `${platformLabel(platform)} · 本机` : "请稍候"}</span>
            </div>
          </div>
          <div className="device-address">
            <WifiIcon size={14} />
            <span>{system?.addresses[0] || "未检测到局域网地址"}</span>
          </div>
        </div>

        <nav className="nav">
          <button
            className={`nav-item ${tab === "host" ? "is-active" : ""}`}
            onClick={() => setTab("host")}
          >
            <BroadcastIcon size={18} />
            <span className="nav-copy">
              <strong>被控端</strong>
              <em>{running ? "共享中" : "未开启"}</em>
            </span>
            {running && <span className="nav-dot is-live" />}
          </button>
          <button
            className={`nav-item ${tab === "viewer" ? "is-active" : ""}`}
            onClick={() => setTab("viewer")}
          >
            <CursorIcon size={18} />
            <span className="nav-copy">
              <strong>控制端</strong>
              <em>{viewer ? "控制中" : "发现设备"}</em>
            </span>
            {viewer && <span className="nav-dot is-live" />}
          </button>
          <button
            className={`nav-item ${tab === "settings" ? "is-active" : ""}`}
            onClick={() => setTab("settings")}
          >
            <GearIcon size={18} />
            <span className="nav-copy">
              <strong>设置</strong>
              <em>设备与画质</em>
            </span>
          </button>
        </nav>

        <div className="sidebar-spacer" />

        <div className="sidebar-status">
          <div className="status-line">
            <span className={`status-dot ${running ? "is-live" : ""}`} />
            <span>{running ? "被控端正在广播" : "被控端未广播"}</span>
          </div>
          <div className="status-line">
            <span className={`status-dot ${viewer ? "is-live" : ""}`} />
            <span>{viewer ? `正在控制 ${viewer.hostName}` : "当前未控制设备"}</span>
          </div>
        </div>

        <div className="sidebar-footer">
          <span>v{system?.appVersion || "0.1.0"}</span>
          <span className="encrypted">
            <LockIcon size={12} /> 端到端加密
          </span>
        </div>
      </aside>

      <main className="main">
        <div className="topbar">
          <div className="crumbs">
            <span>Sys2Sys</span>
            <span className="crumb-sep">/</span>
            <strong>{TAB_META[tab].title}</strong>
            <span className="crumb-sub">{TAB_META[tab].subtitle}</span>
          </div>
          <div className="topbar-right">
            {running && (
              <button className="pill is-live" onClick={() => setTab("host")}>
                <span className="status-dot is-live" /> 被控端运行中
              </button>
            )}
            {viewer && (
              <button className="pill is-live" onClick={() => setTab("viewer")}>
                <span className="status-dot is-live" /> 正在控制 {viewer.hostName}
              </button>
            )}
            {!running && !viewer && (
              <span className="pill">
                <LockIcon size={13} /> 仅限局域网
              </span>
            )}
          </div>
        </div>

        <div className={`main-scroll ${hasStage ? "has-stage" : ""}`}>
          {tab === "host" && (
            <HostPanel
              system={system}
              settings={settings}
              host={host}
              monitors={monitors}
              permissions={permissions}
              busy={busy}
              onStart={() => void startHost()}
              onStop={() => void stopHost()}
              onMonitorChange={(id) => void changeMonitor(id)}
              onQualityChange={changeQuality}
              onRefreshPermissions={() => void refreshPermissions()}
              onOpenPermission={(kind) => void openPermission(kind)}
              onRequestScreenPermission={() => void requestScreenPermission()}
              onResetPermissions={() => void resetPermissions()}
              onRefreshMonitors={() => void refreshMonitors()}
              onNotice={pushNotice}
            />
          )}

          {tab === "viewer" && (
            <ViewerPanel
              system={system}
              devices={devices}
              connection={connection}
              viewer={viewer}
              latency={latency}
              videoInfo={videoInfo}
              onConnect={connect}
              onDisconnect={() => void disconnect()}
              onRefreshDiscovery={() => setDiscoveryKey((key) => key + 1)}
              onNotice={pushNotice}
            />
          )}

          {tab === "settings" && (
            <SettingsPanel system={system} settings={settings} onPatch={patchSettings} />
          )}

          {!booted && (
            <div className="boot-overlay">
              <SpinnerIcon size={22} />
              正在启动 Sys2Sys…
            </div>
          )}
        </div>
      </main>

      <Toast notice={notice} onClose={() => setNotice(null)} />
    </div>
  );
}
