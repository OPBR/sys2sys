// SPDX-License-Identifier: MIT OR Apache-2.0

export function osLabel(os?: string | null): string {
  switch (os) {
    case "macos":
    case "mac":
    case "darwin":
      return "macOS";
    case "windows":
    case "win":
      return "Windows";
    case "linux":
      return "Linux";
    default:
      return os || "未知系统";
  }
}

export function formatDuration(totalSeconds: number): string {
  const seconds = Math.max(0, Math.floor(totalSeconds));
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  const s = seconds % 60;
  if (h > 0) return `${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  return `${m}:${String(s).padStart(2, "0")}`;
}

export function formatClock(timestamp: number): string {
  if (!timestamp) return "—";
  return new Date(timestamp).toLocaleTimeString("zh-CN", { hour12: false });
}

export function errorText(err: unknown): string {
  if (typeof err === "string") return err;
  if (err instanceof Error) return err.message;
  try {
    return JSON.stringify(err);
  } catch {
    return "未知错误";
  }
}

export function platformLabel(platform?: string): string {
  switch (platform) {
    case "macos":
      return "macOS";
    case "windows":
      return "Windows";
    case "linux":
      return "Linux";
    default:
      return platform || "本机";
  }
}
