// SPDX-License-Identifier: MIT OR Apache-2.0

import { deflateSync } from "node:zlib";
import { writeFileSync } from "node:fs";

// Generates the 1024x1024 source icon used by `tauri icon`.
const SIZE = 1024;
const data = Buffer.alloc(SIZE * SIZE * 4); // straight-alpha RGBA

function clamp(value, min, max) {
  return Math.min(max, Math.max(min, value));
}

function smoothCoverage(distance) {
  return clamp(0.5 - distance, 0, 1);
}

function sdRoundedRect(px, py, cx, cy, halfWidth, halfHeight, radius) {
  const qx = Math.abs(px - cx) - (halfWidth - radius);
  const qy = Math.abs(py - cy) - (halfHeight - radius);
  return Math.min(Math.max(qx, qy), 0) + Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) - radius;
}

function blendPixel(x, y, r, g, b, alpha) {
  if (x < 0 || y < 0 || x >= SIZE || y >= SIZE || alpha <= 0) return;
  const index = (y * SIZE + x) * 4;
  const srcA = clamp(alpha, 0, 1);
  const dstA = data[index + 3] / 255;
  const outA = srcA + dstA * (1 - srcA);
  if (outA <= 0) return;
  data[index] = Math.round((r * srcA + data[index] * dstA * (1 - srcA)) / outA);
  data[index + 1] = Math.round((g * srcA + data[index + 1] * dstA * (1 - srcA)) / outA);
  data[index + 2] = Math.round((b * srcA + data[index + 2] * dstA * (1 - srcA)) / outA);
  data[index + 3] = Math.round(outA * 255);
}

function fillShape(sdf, color, alpha = 1) {
  for (let y = 0; y < SIZE; y += 1) {
    for (let x = 0; x < SIZE; x += 1) {
      const coverage = smoothCoverage(sdf(x + 0.5, y + 0.5));
      if (coverage > 0) blendPixel(x, y, color[0], color[1], color[2], alpha * coverage);
    }
  }
}

function strokeShape(sdf, halfWidth, color, alpha = 1) {
  for (let y = 0; y < SIZE; y += 1) {
    for (let x = 0; x < SIZE; x += 1) {
      const distance = Math.abs(sdf(x + 0.5, y + 0.5)) - halfWidth;
      const coverage = smoothCoverage(distance);
      if (coverage > 0) blendPixel(x, y, color[0], color[1], color[2], alpha * coverage);
    }
  }
}

function strokeSegment(x1, y1, x2, y2, halfWidth, color, alpha = 1) {
  const dx = x2 - x1;
  const dy = y2 - y1;
  const lengthSq = dx * dx + dy * dy;
  const pad = halfWidth + 2;
  const minX = Math.floor(Math.min(x1, x2) - pad);
  const maxX = Math.ceil(Math.max(x1, x2) + pad);
  const minY = Math.floor(Math.min(y1, y2) - pad);
  const maxY = Math.ceil(Math.max(y1, y2) + pad);

  for (let y = minY; y <= maxY; y += 1) {
    for (let x = minX; x <= maxX; x += 1) {
      const px = x + 0.5;
      const py = y + 0.5;
      const t = clamp(((px - x1) * dx + (py - y1) * dy) / lengthSq, 0, 1);
      const distance = Math.hypot(px - (x1 + t * dx), py - (y1 + t * dy)) - halfWidth;
      const coverage = smoothCoverage(distance);
      if (coverage > 0) blendPixel(x, y, color[0], color[1], color[2], alpha * coverage);
    }
  }
}

// Background plate with a diagonal teal -> blue gradient.
const plate = (x, y) => sdRoundedRect(x, y, 512, 512, 470, 470, 210);
for (let y = 0; y < SIZE; y += 1) {
  for (let x = 0; x < SIZE; x += 1) {
    const coverage = smoothCoverage(plate(x + 0.5, y + 0.5));
    if (coverage <= 0) continue;

    const t = clamp((x * 0.62 + y * 0.38) / SIZE, 0, 1);
    const eased = t * t * (3 - 2 * t);
    const r = Math.round(15 + (29 - 15) * eased);
    const g = Math.round(118 + (78 - 118) * eased);
    const b = Math.round(110 + (216 - 110) * eased);

    // Soft highlight in the upper-left.
    const glow = Math.max(0, 1 - Math.hypot(x - 290, y - 210) / 520);
    const lift = glow * glow * 0.16;

    blendPixel(
      x,
      y,
      Math.round(r + (255 - r) * lift),
      Math.round(g + (255 - g) * lift),
      Math.round(b + (255 - b) * lift),
      coverage,
    );
  }
}

// Inner hairline border.
strokeShape((x, y) => sdRoundedRect(x, y, 512, 512, 404, 404, 170), 2, [255, 255, 255], 0.16);

// Back monitor.
const back = (x, y) => sdRoundedRect(x, y, 435, 460, 265, 190, 62);
fillShape(back, [5, 17, 33], 0.94);
strokeShape(back, 13, [153, 246, 228], 0.9);

// Shadow under the front monitor.
const shadow = (x, y) => sdRoundedRect(x, y, 674, 636, 240, 180, 56);
fillShape(shadow, [1, 5, 11], 0.4);

// Front monitor.
const front = (x, y) => sdRoundedRect(x, y, 660, 620, 240, 180, 56);
fillShape(front, [8, 22, 43], 0.98);
strokeShape(front, 13, [224, 242, 254], 0.94);

// Bidirectional control arrows inside the front monitor.
const arrowColor = [45, 212, 191];
strokeSegment(512, 638, 808, 638, 13, arrowColor, 1);
strokeSegment(808, 638, 756, 606, 11, arrowColor, 1);
strokeSegment(808, 638, 756, 670, 11, arrowColor, 1);
strokeSegment(512, 638, 564, 606, 11, arrowColor, 1);
strokeSegment(512, 638, 564, 670, 11, arrowColor, 1);

// ---- PNG encoding ---------------------------------------------------------

const crcTable = new Uint32Array(256);
for (let n = 0; n < 256; n += 1) {
  let c = n;
  for (let k = 0; k < 8; k += 1) {
    c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  }
  crcTable[n] = c >>> 0;
}

function crc32(buffer) {
  let crc = 0xffffffff;
  for (const byte of buffer) {
    crc = crcTable[(crc ^ byte) & 0xff] ^ (crc >>> 8);
  }
  return (crc ^ 0xffffffff) >>> 0;
}

function chunk(type, payload) {
  const length = Buffer.alloc(4);
  length.writeUInt32BE(payload.length, 0);
  const typeBuffer = Buffer.from(type, "ascii");
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(Buffer.concat([typeBuffer, payload])), 0);
  return Buffer.concat([length, typeBuffer, payload, crc]);
}

const raw = Buffer.alloc(SIZE * (SIZE * 4 + 1));
for (let y = 0; y < SIZE; y += 1) {
  const rowStart = y * (SIZE * 4 + 1);
  raw[rowStart] = 0; // filter: none
  data.copy(raw, rowStart + 1, y * SIZE * 4, (y + 1) * SIZE * 4);
}

const ihdr = Buffer.alloc(13);
ihdr.writeUInt32BE(SIZE, 0);
ihdr.writeUInt32BE(SIZE, 4);
ihdr[8] = 8; // bit depth
ihdr[9] = 6; // RGBA
ihdr[10] = 0;
ihdr[11] = 0;
ihdr[12] = 0;

const png = Buffer.concat([
  Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
  chunk("IHDR", ihdr),
  chunk("IDAT", deflateSync(raw, { level: 9 })),
  chunk("IEND", Buffer.alloc(0)),
]);

writeFileSync("app-icon.png", png);
console.log(`wrote app-icon.png (${SIZE}x${SIZE}, ${png.length} bytes)`);
