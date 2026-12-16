# Changelog

All notable changes to Sys2Sys are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [0.1.6] — 2026-12-16

### Fixed

- Screen scaling during capture now uses `fast_image_resize` (SIMD) with the same Lanczos3 filter instead of `image`'s scalar implementation. On a 2560×1600 Retina display, resizing a frame to 1920×1200 dropped from ~120 ms to ~18 ms in a local benchmark, so the host can sustain the configured frame rate instead of stalling every frame and burning a CPU core.

### Changed

- Minimum supported Rust version raised to 1.87.0 for `fast_image_resize`.

## [0.1.5] — 2026-12-15

### Fixed

- macOS release builds are now properly ad-hoc signed as an app bundle (`APPLE_SIGNING_IDENTITY=-`). Without a signing identity, Tauri left the universal `.app` improperly signed (`Info.plist` not bound, sealed resources absent, x86_64 slice unsigned), so macOS TCC stored a code requirement that did not match the running arm64 process. Screen Recording and Accessibility could show as granted yet still fail, even after removing and re-adding the app. The bundle signature now binds Info.plist/resources and signs both universal slices, and TCC matches the app's designated requirement.

## [0.1.4] — 2026-12-15

### Added

- macOS **Reset permissions** button in the host permission card. It clears this app's stale Screen Recording and Accessibility TCC records so a new grant can be added after an update or reinstall.
- Documentation for re-authorizing ad-hoc macOS builds after updates, including the free-distribution trade-offs without an Apple Developer ID.

## [0.1.3] — 2026-12-14

### Fixed

- Fullscreen now also hides the remote toolbar and hint, leaving only the remote canvas; a floating exit button remains in the top-right corner.

### Changed

- The host video queue now holds at most two frames instead of eight, so network backpressure drops stale frames instead of adding hundreds of milliseconds of latency.
- Heartbeat replies are best-effort, so a full video queue never pauses the host's input reader.

## [0.1.2] — 2026-12-14

### Fixed

- Only usable LAN IPv4 addresses are advertised and shown; virtual adapters (WSL, Hyper-V, VPN) and stale addresses on disconnected NICs are excluded.
- The viewer tries every address advertised by a discovered host instead of a single arbitrary one.
- Fixed random mid-session disconnects. Both peers polled `read_secure` with a 1-second timeout and restarted the read on timeout; `read_exact` is not cancellation-safe, so a timeout in the middle of a large video frame discarded the bytes already consumed and desynchronized the encrypted framing. Reads now use a terminal 15-second liveness timeout, so a frame is never cancelled halfway through.
- Added 10-second write timeouts so a stalled peer cannot wedge a session forever.
- Added automatic reconnection (up to 5 attempts, 2 seconds apart) after transient drops such as a sleeping host or a Wi-Fi blip. PIN, protocol, and identity errors are not retried.
- Prevented system/display sleep while sharing or controlling; a sleeping machine was a common cause of apparently random disconnects.
- Release builds now use `panic = "unwind"`, so a panic in one capture or input task no longer terminates the whole application. A panicking capture/input thread ends the session cleanly, and the host releases its single-session slot even while unwinding.

### Changed

- Video frames are delivered over a loopback binary WebSocket instead of base64-encoded Tauri events. The Tauri event path remains as an automatic fallback if the WebSocket cannot connect.
- Loopback video frames use reference-counted `Bytes`, avoiding a full JPEG copy per frame.
- Raised the default capture quality to 1920 px / JPEG 75 and switched scaling to Lanczos3 for sharper text.
- Fullscreen now uses the Tauri window fullscreen API and hides the app sidebar/topbar, so the remote screen actually fills the display.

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
