// SPDX-License-Identifier: MIT OR Apache-2.0

import { useCallback, useEffect, useRef, useState } from "react";
import type { PointerEvent as ReactPointerEvent } from "react";
import { api } from "../lib/ipc";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { base64ToBytes, clamp01 } from "../lib/base64";
import { frameBus } from "../lib/frames";
import { modifierMask } from "../lib/keys";
import { osLabel } from "../lib/format";
import {
  KeyboardIcon,
  MaximizeIcon,
  MinimizeIcon,
  MonitorIcon,
  PowerIcon,
  SpinnerIcon,
  WifiIcon,
} from "./Icons";
import type { InputEvent, VideoInfoPayload, ViewerInfo } from "../types";

interface Props {
  info: ViewerInfo;
  latency: number | null;
  videoInfo: VideoInfoPayload | null;
  localPlatform: string;
  onDisconnect: () => void;
}

function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return (
    target.tagName === "INPUT" ||
    target.tagName === "TEXTAREA" ||
    target.tagName === "SELECT" ||
    target.isContentEditable
  );
}

function pointFromEvent(event: ReactPointerEvent<HTMLCanvasElement>) {
  const rect = event.currentTarget.getBoundingClientRect();
  return {
    x: clamp01((event.clientX - rect.left) / Math.max(1, rect.width)),
    y: clamp01((event.clientY - rect.top) / Math.max(1, rect.height)),
  };
}

export function RemoteStage({ info, latency, videoInfo, localPlatform, onDisconnect }: Props) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const stageRef = useRef<HTMLDivElement | null>(null);
  const pendingFrame = useRef<ArrayBuffer | null>(null);
  const decoding = useRef(false);
  const frameCounter = useRef(0);
  const lastFrameAt = useRef(0);
  const lastPointer = useRef<{ x: number; y: number } | null>(null);
  const moveQueued = useRef(false);
  const pressedButtons = useRef(new Set<number>());

  const [keyboard, setKeyboard] = useState(true);
  const [fps, setFps] = useState(0);
  const [resolution, setResolution] = useState(
    videoInfo ? `${videoInfo.width}×${videoInfo.height}` : `${info.width}×${info.height}`,
  );
  const [waiting, setWaiting] = useState(true);
  const [fullscreen, setFullscreen] = useState(false);

  useEffect(() => {
    lastFrameAt.current = performance.now();
  }, []);

  const send = useCallback((event: InputEvent) => {
    void api.sendInput(event).catch(() => {
      /* The session may have just closed; input is best-effort. */
    });
  }, []);

  // A Mac user's Command key should act as Ctrl on a Windows host, and a
  // Windows user's Ctrl should act as Command on a Mac host. Without this,
  // cross-platform copy/paste and other shortcuts feel broken.
  const hostIsMac = info.hostOs === "macos";
  const swapPrimaryModifier = (localPlatform === "macos") !== hostIsMac;

  const translateCode = useCallback(
    (code: string) => {
      if (!swapPrimaryModifier) return code;
      if (hostIsMac) {
        if (code === "ControlLeft") return "MetaLeft";
        if (code === "ControlRight") return "MetaRight";
      } else {
        if (code === "MetaLeft" || code === "OSLeft") return "ControlLeft";
        if (code === "MetaRight" || code === "OSRight") return "ControlRight";
      }
      return code;
    },
    [hostIsMac, swapPrimaryModifier],
  );

  const translateModifiers = useCallback(
    (event: KeyboardEvent) => {
      let mask = modifierMask(event);
      if (swapPrimaryModifier) {
        if (hostIsMac) {
          if (mask & 2) mask = (mask & ~2) | 8;
        } else if (mask & 8) {
          mask = (mask & ~8) | 2;
        }
      }
      return mask;
    },
    [hostIsMac, swapPrimaryModifier],
  );

  const releaseEverything = useCallback(() => {
    for (const button of pressedButtons.current) {
      send({ kind: "mouse_button", button, pressed: false });
    }
    pressedButtons.current.clear();
    send({ kind: "key_release_all" });
  }, [send]);

  const drawBitmap = useCallback((bitmap: ImageBitmap) => {
    const canvas = canvasRef.current;
    if (!canvas) {
      bitmap.close();
      return;
    }
    if (canvas.width !== bitmap.width) canvas.width = bitmap.width;
    if (canvas.height !== bitmap.height) canvas.height = bitmap.height;
    const ctx = canvas.getContext("2d", { alpha: false });
    if (ctx) {
      ctx.imageSmoothingEnabled = true;
      ctx.imageSmoothingQuality = "high";
      ctx.drawImage(bitmap, 0, 0);
    }
    setResolution((prev) => {
      const next = `${bitmap.width}×${bitmap.height}`;
      return prev === next ? prev : next;
    });
    bitmap.close();
    lastFrameAt.current = performance.now();
    setWaiting(false);
  }, []);

  // Binary frames arrive over a loopback WebSocket. The Tauri event path is
  // kept as a fallback and is used automatically when no WebSocket client is
  // connected (or if the WebSocket fails).
  useEffect(() => {
    let cancelled = false;
    let receivedOverSocket = false;

    async function pump() {
      if (decoding.current || cancelled) return;
      const frame = pendingFrame.current;
      if (!frame) return;
      pendingFrame.current = null;
      decoding.current = true;
      try {
        const blob = new Blob([frame], { type: "image/jpeg" });
        const bitmap = await createImageBitmap(blob);
        if (cancelled) {
          bitmap.close();
          return;
        }
        drawBitmap(bitmap);
      } catch {
        /* Skip a corrupt frame and keep the stream alive. */
      } finally {
        decoding.current = false;
        if (!cancelled && pendingFrame.current) void pump();
      }
    }

    const enqueue = (bytes: ArrayBuffer) => {
      pendingFrame.current = bytes;
      frameCounter.current += 1;
      void pump();
    };

    const unsubscribe = frameBus.subscribe((frame) => {
      const bytes = base64ToBytes(frame.data);
      enqueue(bytes.buffer);
    });

    let socket: WebSocket | null = null;
    let fallbackTimer: number | null = null;
    if (info.streamPort > 0) {
      socket = new WebSocket(`ws://127.0.0.1:${info.streamPort}`);
      socket.binaryType = "arraybuffer";
      fallbackTimer = window.setTimeout(() => {
        if (!cancelled && !receivedOverSocket) socket?.close();
      }, 2500);
      socket.onmessage = (event) => {
        if (cancelled || !(event.data instanceof ArrayBuffer)) return;
        receivedOverSocket = true;
        if (fallbackTimer !== null) {
          window.clearTimeout(fallbackTimer);
          fallbackTimer = null;
        }
        enqueue(event.data);
      };
      socket.onerror = () => {
        /* Tauri event fallback remains active */
      };
    }

    return () => {
      cancelled = true;
      unsubscribe();
      if (fallbackTimer !== null) window.clearTimeout(fallbackTimer);
      socket?.close();
    };
  }, [info.streamPort, drawBitmap]);

  useEffect(() => {
    const timer = window.setInterval(() => {
      setFps(frameCounter.current);
      frameCounter.current = 0;
      setWaiting(performance.now() - lastFrameAt.current > 2200);
    }, 1000);
    return () => window.clearInterval(timer);
  }, []);

  // Wheel must be a native non-passive listener so the page does not scroll.
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const onWheel = (event: WheelEvent) => {
      event.preventDefault();
      send({
        kind: "wheel",
        dx: event.deltaX / 100,
        dy: event.deltaY / 100,
      });
    };
    canvas.addEventListener("wheel", onWheel, { passive: false });
    return () => canvas.removeEventListener("wheel", onWheel);
  }, [send]);

  // Global keyboard capture. Using the capture phase makes sure the remote
  // session sees keys before the local webview handles them.
  useEffect(() => {
    if (!keyboard) return;

    const onKeyDown = (event: KeyboardEvent) => {
      if (isEditableTarget(event.target)) return;
      if (event.code === "Escape" && event.ctrlKey && event.altKey && event.shiftKey) {
        event.preventDefault();
        event.stopPropagation();
        setKeyboard(false);
        return;
      }
      event.preventDefault();
      event.stopPropagation();
      send({
        kind: "key",
        code: translateCode(event.code),
        key: event.key,
        pressed: true,
        modifiers: translateModifiers(event),
      });
    };

    const onKeyUp = (event: KeyboardEvent) => {
      if (isEditableTarget(event.target)) return;
      event.preventDefault();
      event.stopPropagation();
      send({
        kind: "key",
        code: translateCode(event.code),
        key: event.key,
        pressed: false,
        modifiers: translateModifiers(event),
      });
    };

    window.addEventListener("keydown", onKeyDown, true);
    window.addEventListener("keyup", onKeyUp, true);
    return () => {
      window.removeEventListener("keydown", onKeyDown, true);
      window.removeEventListener("keyup", onKeyUp, true);
      send({ kind: "key_release_all" });
    };
  }, [keyboard, send, translateCode, translateModifiers]);

  useEffect(() => {
    const onBlur = () => releaseEverything();
    window.addEventListener("blur", onBlur);
    return () => {
      window.removeEventListener("blur", onBlur);
      releaseEverything();
    };
  }, [releaseEverything]);

  useEffect(() => {
    const win = getCurrentWindow();
    let disposed = false;
    let unlisten: (() => void) | undefined;

    const apply = (value: boolean) => {
      setFullscreen(value);
      document.body.classList.toggle("stage-fullscreen", value);
    };

    void win
      .isFullscreen()
      .then(apply)
      .catch(() => {});
    void win
      .onResized(async () => {
        try {
          apply(await win.isFullscreen());
        } catch {
          /* ignore */
        }
      })
      .then((fn) => {
        if (disposed) fn();
        else unlisten = fn;
      });

    const onDomFullscreen = () => apply(!!document.fullscreenElement);
    document.addEventListener("fullscreenchange", onDomFullscreen);

    return () => {
      disposed = true;
      unlisten?.();
      document.removeEventListener("fullscreenchange", onDomFullscreen);
      document.body.classList.remove("stage-fullscreen");
      void win
        .isFullscreen()
        .then((value) => {
          if (value) void win.setFullscreen(false);
        })
        .catch(() => {});
    };
  }, []);

  const handlePointerDown = (event: ReactPointerEvent<HTMLCanvasElement>) => {
    event.preventDefault();
    event.currentTarget.focus();
    try {
      event.currentTarget.setPointerCapture(event.pointerId);
    } catch {
      /* ignore */
    }
    const point = pointFromEvent(event);
    send({ kind: "mouse_move", ...point });
    send({ kind: "mouse_button", button: event.button, pressed: true });
    pressedButtons.current.add(event.button);
  };

  const handlePointerMove = (event: ReactPointerEvent<HTMLCanvasElement>) => {
    const point = pointFromEvent(event);
    lastPointer.current = point;
    if (moveQueued.current) return;
    moveQueued.current = true;
    requestAnimationFrame(() => {
      moveQueued.current = false;
      const latest = lastPointer.current;
      if (latest) send({ kind: "mouse_move", ...latest });
    });
  };

  const handlePointerUp = (event: ReactPointerEvent<HTMLCanvasElement>) => {
    event.preventDefault();
    if (pressedButtons.current.delete(event.button)) {
      send({ kind: "mouse_button", button: event.button, pressed: false });
    }
    try {
      event.currentTarget.releasePointerCapture(event.pointerId);
    } catch {
      /* ignore */
    }
  };

  const toggleFullscreen = async () => {
    const win = getCurrentWindow();
    try {
      const next = !(await win.isFullscreen());
      await win.setFullscreen(next);
      setFullscreen(next);
      document.body.classList.toggle("stage-fullscreen", next);
    } catch {
      try {
        if (document.fullscreenElement) {
          await document.exitFullscreen();
        } else {
          await stageRef.current?.requestFullscreen();
        }
      } catch {
        /* ignore unavailable fullscreen */
      }
    }
  };

  const latencyClass =
    latency == null ? "" : latency < 80 ? "is-good" : latency < 200 ? "is-mid" : "is-bad";

  return (
    <div className="remote-shell">
      <div className="remote-toolbar">
        <div className="remote-identity">
          <span className="live-dot" />
          <div>
            <strong>{info.hostName}</strong>
            <span>
              {osLabel(info.hostOs)} · {info.addr}
            </span>
          </div>
        </div>

        <div className="remote-stats">
          <span className="stat-chip">
            <MonitorIcon size={14} /> {resolution}
          </span>
          <span className="stat-chip">
            <WifiIcon size={14} /> {info.monitorName || "远程桌面"}
          </span>
          <span className={`stat-chip latency ${latencyClass}`}>
            {latency == null ? "— ms" : `${latency} ms`}
          </span>
          <span className="stat-chip">{fps} fps</span>
        </div>

        <div className="remote-actions">
          <button
            className={`btn btn-tool ${keyboard ? "is-active" : ""}`}
            onClick={() => setKeyboard((value) => !value)}
            title={keyboard ? "关闭键盘捕获（Ctrl+Alt+Shift+Esc）" : "开启键盘捕获"}
          >
            <KeyboardIcon size={16} />
            {keyboard ? "键盘已捕获" : "键盘未捕获"}
          </button>
          <button
            className="icon-btn"
            onClick={() => void toggleFullscreen()}
            title={fullscreen ? "退出全屏" : "全屏"}
          >
            {fullscreen ? <MinimizeIcon size={17} /> : <MaximizeIcon size={17} />}
          </button>
          <button className="btn btn-danger btn-tool" onClick={onDisconnect}>
            <PowerIcon size={16} />
            断开
          </button>
        </div>
      </div>

      <div ref={stageRef} className="remote-stage">
        <canvas
          ref={canvasRef}
          className="remote-canvas"
          onPointerDown={handlePointerDown}
          onPointerMove={handlePointerMove}
          onPointerUp={handlePointerUp}
          onPointerCancel={handlePointerUp}
          onContextMenu={(event) => event.preventDefault()}
          tabIndex={0}
        />
        {waiting && (
          <div className="remote-waiting">
            <SpinnerIcon size={26} />
            <strong>正在等待远端画面…</strong>
            <span>请确认被控端已授权屏幕录制，并保持共享开启</span>
          </div>
        )}
        <div className="remote-hint">
          点击画面开始控制 · {keyboard ? "键盘输入将发送到远端" : "键盘仅在本机生效"}
        </div>
        {fullscreen && (
          <button
            type="button"
            className="remote-exit-fullscreen"
            onClick={() => void toggleFullscreen()}
            title="退出全屏"
          >
            <MinimizeIcon size={15} />
            退出全屏
          </button>
        )}
      </div>
    </div>
  );
}
