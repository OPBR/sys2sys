// SPDX-License-Identifier: MIT OR Apache-2.0

import type { QualitySettings } from "../types";

interface Props {
  quality: QualitySettings;
  onChange: (quality: QualitySettings) => void;
  disabled?: boolean;
}

export function QualityControls({ quality, onChange, disabled }: Props) {
  return (
    <div className="quality-controls">
      <label className="range-row">
        <span className="range-label">
          帧率 <b>{quality.fps} fps</b>
        </span>
        <input
          type="range"
          min={3}
          max={30}
          step={1}
          value={quality.fps}
          disabled={disabled}
          onChange={(e) => onChange({ ...quality, fps: Number(e.target.value) })}
        />
      </label>
      <label className="range-row">
        <span className="range-label">
          画面宽度 <b>{quality.maxWidth} px</b>
        </span>
        <input
          type="range"
          min={640}
          max={2560}
          step={160}
          value={quality.maxWidth}
          disabled={disabled}
          onChange={(e) => onChange({ ...quality, maxWidth: Number(e.target.value) })}
        />
      </label>
      <label className="range-row">
        <span className="range-label">
          JPEG 质量 <b>{quality.jpegQuality}</b>
        </span>
        <input
          type="range"
          min={30}
          max={90}
          step={5}
          value={quality.jpegQuality}
          disabled={disabled}
          onChange={(e) => onChange({ ...quality, jpegQuality: Number(e.target.value) })}
        />
      </label>
      <p className="field-note">
        局域网内建议 12–20 fps、1920 px。若网络卡顿，优先降低帧率与画面宽度。
      </p>
    </div>
  );
}
