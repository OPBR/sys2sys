# Changelog

All notable changes to Sys2Sys are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Fixed

- Only usable LAN IPv4 addresses are advertised and shown; virtual adapters (WSL, Hyper-V, VPN) and stale addresses on disconnected NICs are excluded.
- The viewer tries every address advertised by a discovered host instead of a single arbitrary one.

## [0.1.1] — 2026-12-11

### Fixed

- Fixed a macOS crash when injecting keyboard events. enigo resolved `Key::Unicode` through HIToolbox/TSM on a background thread, which violates a main-queue assertion and terminates the app with SIGTRAP. macOS now uses virtual keycodes (`Key::Other`) for physical keys instead.

### Changed

- Changed the macOS bundle identifier to `xyz.opbr.sys2sys` to avoid stale TCC entries from earlier ad-hoc builds. Existing installations must grant Screen Recording and Accessibility to the new app once.

## [0.1.0] — 2026-12-11

Initial public alpha.

### Added

- Automated GitHub Release workflow for tagged builds (macOS Universal `.dmg`, Windows x64 `.exe`) with SHA-256 checksums.
- Version consistency check across `package.json`, `Cargo.toml`, `tauri.conf.json`, and release tags.
- Live VitePress documentation at <https://sys2sys.opbr.xyz>.
- Bidirectional Windows ↔ macOS remote control from one application.
- mDNS discovery (`_sys2sys._tcp.local.`) plus manual `IP:port` connections.
- Screen capture (xcap), scaling, JPEG encoding, and Canvas rendering.
- Mouse, wheel, and keyboard injection (enigo) with Command ↔ Ctrl translation.
- X25519 ephemeral key exchange, HKDF-SHA256, and ChaCha20-Poly1305 per-frame encryption.
- Six-digit PIN pairing, automatic PIN rotation after five failures, single-viewer enforcement.
- macOS Accessibility and Screen Recording checks with settings shortcuts.
- Live quality controls (FPS, width, JPEG quality).
- Dark Chinese UI with responsive layout.
- pnpm, oxlint, oxfmt, lefthook, secretlint, VitePress docs, and CI.

### Security

- The PIN authenticates the handshake but is not used to derive session keys.
- Independent per-direction keys and nonce counters; any AEAD failure terminates the session.
- Frame-size limits, handshake timeouts, bounded video queues, and drop-oldest frame behavior.
- Repository defaults ignore environment files, certificates, private keys, and signing material.

### Known limitations

- Video uses JPEG over TCP; no WebRTC or hardware encoding yet.
- No clipboard sync, audio, file transfer, or session recording.
- No persistent device identity or TOFU.
- IME composition and non-QWERTY layouts need more work.
- Windows builds are not yet part of CI and must be verified manually.
