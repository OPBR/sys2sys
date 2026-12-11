// SPDX-License-Identifier: MIT OR Apache-2.0

import type { FramePayload } from "../types";

type FrameListener = (frame: FramePayload) => void;

const listeners = new Set<FrameListener>();

/**
 * A tiny fan-out bus for video frames. Frames arrive from a single Tauri
 * event listener in App and are consumed by the remote stage. Keeping this
 * outside React state avoids a re-render for every frame (~10-15 per second).
 */
export const frameBus = {
  push(frame: FramePayload) {
    for (const listener of listeners) listener(frame);
  },
  subscribe(listener: FrameListener) {
    listeners.add(listener);
    return () => {
      listeners.delete(listener);
    };
  },
};
