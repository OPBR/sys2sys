# Security Policy

## Supported versions

| Version        | Supported                              |
| -------------- | -------------------------------------- |
| `0.1.x`        | Yes — alpha, security reports accepted |
| Older versions | No                                     |

Sys2Sys is in alpha. Security fixes target the latest release.

## Reporting a vulnerability

Please use GitHub's **private vulnerability reporting** (Security → Report a vulnerability). Do not open a public issue, PR, discussion, or social media post with exploit details.

If private reporting is not enabled, open a minimal issue asking for a private channel. Do not include the vulnerability, PoC, affected addresses, or screenshots.

Please include:

- Affected version, operating system, and role (host/viewer)
- Reproduction steps or a minimal PoC
- Impact assessment: screen access, input injection, auth bypass, denial of service, information disclosure
- Whether you validated it on real devices
- Optional credit preference

We aim to acknowledge reports within **3 business days** and will coordinate disclosure after a fix is available. Please avoid public disclosure before that.

## Testing boundaries

- Only test devices and networks you own or have explicit permission to test.
- Do not scan, connect to, or interfere with devices you do not own.
- Do not run denial-of-service tests against production networks.
- Never include real PINs, screen contents, chat logs, or personal data in a report.

## In scope

- Handshake, PIN authentication, key derivation, and AEAD usage
- Authentication bypass, man-in-the-middle, replay, downgrade
- Remote input injection, privilege escalation, code execution
- Unauthorized screen or input disclosure
- Denial of service under realistic LAN conditions
- Known high-severity vulnerabilities in dependencies

## Out of scope

- Attacks requiring physical access, administrator rights, or an already compromised OS
- Access resulting from a user sharing the PIN or starting sharing on the host
- The 6-digit PIN design itself (documented trade-off)
- Login windows, UAC secure desktop, and other OS-protected surfaces
- Scanning or attacking an instance exposed to the public internet
- Non-high-severity issues in upstream dependencies (report those upstream too)

## Safe harbor

For research that follows this policy, stays on authorized devices, and gives maintainers reasonable time to fix the issue, we will not pursue legal action or platform complaints. Please avoid impacting other people's devices or data.

## Disclosure

After a fix ships, the CHANGELOG and release notes will describe the impact and fixed version. Reporters may be credited with their permission.

## Cryptography notice

Sys2Sys includes standard cryptographic functionality (X25519, HKDF-SHA256, ChaCha20-Poly1305). Users are responsible for complying with export, import, and usage regulations in their jurisdiction.
