// SPDX-License-Identifier: MIT OR Apache-2.0

import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { join } from "node:path";

// `prepare` also runs on CI and on Vercel, where the checkout may not include
// a .git directory. Installing Git hooks there would fail the whole install.
if (!existsSync(".git")) {
  console.log("[sys2sys] Skipping Git hooks: no .git directory.");
  process.exit(0);
}

const binary = join(
  "node_modules",
  ".bin",
  process.platform === "win32" ? "lefthook.cmd" : "lefthook",
);

if (!existsSync(binary)) {
  console.warn("[sys2sys] Skipping Git hooks: lefthook is not installed.");
  process.exit(0);
}

const result = spawnSync(binary, ["install"], {
  stdio: "inherit",
  shell: process.platform === "win32",
});

if (result.error) {
  console.error("[sys2sys] Failed to install Git hooks:", result.error);
  process.exit(1);
}

process.exit(result.status ?? 0);
