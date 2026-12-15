<div align="center">

<img src="src-tauri/icons/128x128@2x.png" width="112" alt="Sys2Sys logo" />

# Sys2Sys

**Bidirectional Windows ↔ macOS remote control over your LAN**

No cloud, no accounts, no port forwarding. Put both machines on the same network, enter a six-digit PIN, and share a screen with keyboard and mouse control.

[![CI](https://github.com/OPBR/sys2sys/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/OPBR/sys2sys/actions/workflows/ci.yml)
[![Docs](https://img.shields.io/badge/docs-online-2dd4bf)](https://sys2sys.opbr.xyz)
[![Release](https://img.shields.io/github/v/release/OPBR/sys2sys?include_prereleases&sort=semver)](https://github.com/OPBR/sys2sys/releases)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-2dd4bf.svg)](#license)
[![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Windows-0ea5e9.svg)](#quick-start)
[![Status](https://img.shields.io/badge/status-alpha-f59e0b.svg)](#status)

**Docs:** <https://sys2sys.opbr.xyz> · **Releases:** <https://github.com/OPBR/sys2sys/releases>

[简体中文](README.md) · English

</div>

---

> [!IMPORTANT]
> **Use Sys2Sys only on devices you own or are explicitly authorized to control.** It is remote-control software. Do not use it for covert monitoring or unauthorized access. The host must start sharing locally, and the PIN is displayed on the host screen.

> [!WARNING]
> Sys2Sys is **0.1.4 alpha**. The protocol and APIs may change, and the code has not received an independent security audit.

## Features

- **True two-way control** — switch between host and viewer in one app; Windows controls macOS and macOS controls Windows.
- **End-to-end encryption** — X25519 ephemeral key exchange, HKDF-SHA256, ChaCha20-Poly1305. The PIN authenticates the handshake and is never used as the session key.
- **LAN discovery** — mDNS `_sys2sys._tcp.local.` plus manual `IP:port` connections.
- **Screen streaming** — Rust capture, scaling and JPEG encoding; Canvas rendering in React. Defaults to 15 fps / 1920 px and is adjustable live.
- **Full input support** — mouse, wheel, keyboard, F1–F20, Command ↔ Ctrl translation, and automatic key release on focus loss.
- **macOS permission guidance** — Accessibility and Screen Recording checks with shortcuts to System Settings.
- **No cloud, no telemetry** — no accounts, no relay, no analytics. Screen and input data stay between the two devices.
- **Auditable** — protocol, cryptography, capture and input code are open source.

## Architecture

<div align="center">
  <img src="docs/public/architecture.svg" alt="Sys2Sys architecture" width="100%" />
</div>

The viewer discovers the host over mDNS, completes an authenticated X25519 handshake with the PIN, and derives per-direction session keys. The host captures the screen, encodes JPEG frames and encrypts them; the viewer sends encrypted input events back for injection.

Deep dives (Chinese):

- [Architecture overview](docs/architecture/overview.md)
- [Wire protocol](docs/architecture/protocol.md)
- [Security model](docs/architecture/security.md)

## Quick start

### Download a prebuilt package

Download the latest alpha build from [GitHub Releases](https://github.com/OPBR/sys2sys/releases):

- **macOS (Universal)**: `.dmg` for Apple Silicon and Intel
- **Windows (x64)**: `.exe` installer
- **Integrity**: verify the download against `SHA256SUMS.txt`

These builds are **unsigned and not notarized**. On macOS, right-click the app and choose Open if Gatekeeper blocks it. On Windows, choose **More info → Run anyway** if SmartScreen appears.

Requirements: Node.js 20.19+ / 22.12+, pnpm 12, Rust stable, and the [Tauri platform prerequisites](https://v2.tauri.app/start/prerequisites/). macOS 11+ or Windows 10/11.

```bash
git clone https://github.com/OPBR/sys2sys.git
cd sys2sys
pnpm install
pnpm tauri:dev
```

If `cargo` is not on your PATH:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

Build installers with `pnpm tauri:build`. Tauri does not cross-compile; build Windows packages on Windows and macOS packages on macOS.

### macOS host permissions

Grant **Accessibility** and **Screen Recording** in System Settings → Privacy & Security, then fully quit and reopen Sys2Sys. In development, macOS may attribute permissions to Terminal/iTerm; authorizing a built `.app` gives more stable TCC identity.

> **Permission still fails after an update/reinstall?** Builds without an Apple Developer ID use ad-hoc signing, so macOS may keep matching the old code signature after an update. Open **Host → macOS permissions**, click **Reset permissions**, then remove the old Sys2Sys entry with `−` in System Settings → Privacy & Security → Screen Recording / Accessibility, re-add the app, and restart it. Unsigned builds need right-click → Open on first launch and re-authorization after each update. Stable permissions across updates require a paid Developer ID signature and notarization.

On Windows, allow Sys2Sys through the firewall for private networks.

## Usage

1. On the host, open **Host**, grant permissions, and click **Start sharing**.
2. Note the six-digit PIN and address.
3. On the viewer, pick the discovered device or enter `IP:port` manually.
4. Enter the PIN and start controlling. The toolbar toggles keyboard capture and fullscreen.
5. Press `Ctrl + Alt + Shift + Esc` locally to release keyboard capture.

See the Chinese [usage guide](docs/guide/usage.md) and [troubleshooting](docs/guide/troubleshooting.md).

## Security

- All traffic stays between the two devices; there is no relay or telemetry.
- Fresh X25519 ephemeral keys per session provide forward secrecy.
- The PIN authenticates the handshake through HMAC proofs in both directions.
- Independent per-direction keys and nonce counters; any AEAD failure terminates the session.
- A six-digit PIN with automatic rotation after five failures and a single viewer. **Never expose the port to the internet.**

Read the [security model](docs/architecture/security.md) for the threat model and known limitations. Report vulnerabilities privately — see [SECURITY.md](SECURITY.md). Do not open a public issue.

## Status

Alpha. Screen sharing and input injection work over a LAN. Planned work includes WebRTC/H.264 video, clipboard and file transfer, audio, precise keymaps and IME support, device identity/TOFU, mixed-DPI monitor mapping, and signed Windows releases.

## Development

```bash
pnpm check        # tsc + oxlint + oxfmt + secretlint
pnpm build
cd src-tauri
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --lib
```

Tooling: pnpm 12, oxlint, oxfmt, lefthook, secretlint, VitePress, and GitHub Actions. The documentation is live at **<https://sys2sys.opbr.xyz>**. Run `pnpm docs:dev` to preview it locally and `pnpm docs:build` for a production build. Deployment is documented in [docs/development/deployment.md](docs/development/deployment.md). Repository hygiene and secret-handling rules are in [docs/development/repository-policy.md](docs/development/repository-policy.md).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and our [Code of Conduct](CODE_OF_CONDUCT.md). Do not include PINs, LAN IPs, device names, logs, certificates, private keys, or user data in issues and pull requests.

## License

Original code is dual-licensed under **MIT OR Apache-2.0**:

- [LICENSE-MIT](LICENSE-MIT)
- [LICENSE-APACHE](LICENSE-APACHE)
- [NOTICE](NOTICE)

Third-party dependencies retain their own licenses.

## Trademarks

Sys2Sys is not affiliated with Apple Inc. or Microsoft Corporation. macOS, Windows and Mac are trademarks of their respective owners, used only to describe compatibility. The software is provided “as is”, without warranty of any kind.
