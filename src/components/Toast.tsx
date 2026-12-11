// SPDX-License-Identifier: MIT OR Apache-2.0

import type { NoticePayload } from "../types";
import { AlertIcon, CheckIcon, ShieldIcon } from "./Icons";

interface Props {
  notice: (NoticePayload & { id: number }) | null;
  onClose: () => void;
}

export function Toast({ notice, onClose }: Props) {
  if (!notice) return null;
  const Icon =
    notice.level === "error" ? AlertIcon : notice.level === "warning" ? ShieldIcon : CheckIcon;
  return (
    <output className={`toast is-${notice.level}`}>
      <span className="toast-icon">
        <Icon size={17} />
      </span>
      <span className="toast-message">{notice.message}</span>
      <button className="toast-close" onClick={onClose} aria-label="关闭">
        ×
      </button>
    </output>
  );
}
