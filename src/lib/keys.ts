// SPDX-License-Identifier: MIT OR Apache-2.0

export function modifierMask(e: {
  shiftKey: boolean;
  ctrlKey: boolean;
  altKey: boolean;
  metaKey: boolean;
}): number {
  // Mirrors the bitmask in src-tauri/src/input.rs.
  return (e.shiftKey ? 1 : 0) | (e.ctrlKey ? 2 : 0) | (e.altKey ? 4 : 0) | (e.metaKey ? 8 : 0);
}
