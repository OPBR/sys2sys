## Sys2Sys — Alpha

LAN-only bidirectional remote control between Windows and macOS, with end-to-end encrypted screen streaming and input control.

**Documentation:** <https://sys2sys.opbr.xyz>

### Downloads

Download the asset that matches your platform:

| Platform                                 | Asset            |
| ---------------------------------------- | ---------------- |
| macOS (Universal: Apple Silicon + Intel) | `.dmg`           |
| Windows (x64)                            | `-setup.exe`     |
| Integrity                                | `SHA256SUMS.txt` |

### Installation

These builds are **unsigned and not notarized**. They are published for early testing.

**macOS**

1. Open the `.dmg` and drag Sys2Sys to Applications.
2. If macOS blocks the app, right-click the app and choose **Open**, then confirm.
3. Alternatively, advanced users can remove the quarantine flag:
   ```bash
   xattr -dr com.apple.quarantine /Applications/Sys2Sys.app
   ```

**Windows**

1. Run the `-setup.exe` installer.
2. If SmartScreen appears, choose **More info** → **Run anyway**.

Verify the downloaded file against `SHA256SUMS.txt` before installing.

### Requirements

- macOS 11+ or Windows 10/11
- Both machines on the same LAN
- macOS host: grant **Accessibility** and **Screen Recording**, then restart the app
- Windows host: allow Sys2Sys through the firewall for private networks

### Security

- All screen and input traffic stays between the two devices; there is no relay or telemetry.
- The six-digit PIN authenticates the handshake; session keys use X25519 + HKDF-SHA256 + ChaCha20-Poly1305.
- Never expose the listening port to the internet.
- Use Sys2Sys only on devices you own or are explicitly authorized to control.
- Report vulnerabilities privately via the repository Security tab. Do not open a public issue.

### Known limitations

- JPEG over TCP; no WebRTC yet.
- No clipboard sync, audio, file transfer, or session recording.
- No persistent device identity / TOFU.
- IME composition and non-QWERTY layouts need more work.

### License

Original code is dual-licensed under MIT OR Apache-2.0. Third-party dependencies retain their own licenses.

### Changes

See the [CHANGELOG](https://github.com/OPBR/sys2sys/blob/main/CHANGELOG.md).
