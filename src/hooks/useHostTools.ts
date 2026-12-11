// SPDX-License-Identifier: MIT OR Apache-2.0

import { useCallback, useEffect, useState } from "react";
import { api, on } from "../lib/ipc";
import type { DiscoveredDevice } from "../types";

/**
 * Starts mDNS browsing while `active` is true. Devices are also pushed from
 * Rust, so the initial invoke result is only a convenience.
 */
export function useDiscovery(active: boolean, refreshKey = 0) {
  const [devices, setDevices] = useState<DiscoveredDevice[]>([]);

  useEffect(() => {
    if (!active) return;

    let disposed = false;
    const unlisteners: Array<() => void> = [];

    void (async () => {
      try {
        const unlisten = await on<DiscoveredDevice[]>("discovery-devices", (list) => {
          if (!disposed) setDevices(list);
        });
        if (disposed) {
          unlisten();
          return;
        }
        unlisteners.push(unlisten);
        const initial = await api.startDiscovery();
        if (!disposed) setDevices(initial);
      } catch (err) {
        console.error("discovery failed", err);
      }
    })();

    return () => {
      disposed = true;
      for (const unlisten of unlisteners) unlisten();
      void api.stopDiscovery().catch(() => {});
    };
    // refreshKey intentionally restarts discovery when the user clicks refresh.
    // oxlint-disable-next-line react/exhaustive-effect-dependencies
  }, [active, refreshKey]);

  return active ? devices : [];
}

export function usePermissions(active: boolean) {
  const [permissions, setPermissions] = useState<Awaited<
    ReturnType<typeof api.checkPermissions>
  > | null>(null);

  const refresh = useCallback(async () => {
    try {
      setPermissions(await api.checkPermissions());
    } catch {
      /* permission probing is best-effort */
    }
  }, []);

  useEffect(() => {
    if (!active) return;
    // Initial probe; subsequent probes run on a timer.
    // oxlint-disable-next-line react/set-state-in-effect
    void refresh();
    const timer = window.setInterval(() => void refresh(), 3000);
    return () => window.clearInterval(timer);
  }, [active, refresh]);

  return { permissions, refresh };
}
