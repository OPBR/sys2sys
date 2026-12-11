// SPDX-License-Identifier: MIT OR Apache-2.0

import { readFileSync } from "node:fs";

function fail(message) {
  console.error(`[version:check] ${message}`);
  process.exit(1);
}

const pkg = JSON.parse(readFileSync("package.json", "utf8"));
const tauri = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));
const cargo = readFileSync("src-tauri/Cargo.toml", "utf8");

const packageSection = cargo.match(/^\[package\]([\s\S]*?)(?=^\[)/m)?.[1] ?? "";
const cargoVersion = packageSection.match(/^version\s*=\s*"([^"]+)"/m)?.[1];

if (!cargoVersion) {
  fail("cannot read the package version from src-tauri/Cargo.toml");
}

const versions = {
  "package.json": pkg.version,
  "src-tauri/Cargo.toml": cargoVersion,
  "src-tauri/tauri.conf.json": tauri.version,
};

const unique = new Set(Object.values(versions));
if (unique.size !== 1) {
  fail(`version mismatch: ${JSON.stringify(versions)}`);
}

const version = pkg.version;
const tag = process.env.GITHUB_REF_NAME;

if (tag?.startsWith("v") && tag !== `v${version}`) {
  fail(`tag ${tag} does not match version v${version}`);
}

console.log(`[version:check] ${version} is consistent${tag ? ` with ref ${tag}` : ""}`);
