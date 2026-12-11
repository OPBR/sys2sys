# Contributing to Sys2Sys

Thanks for taking the time to contribute. Sys2Sys is a LAN-only remote-control tool for Windows and macOS. Contributions of all sizes are welcome — code, docs, translations, platform testing, and design feedback.

By participating, you agree to follow our [Code of Conduct](CODE_OF_CONDUCT.md).

## Development setup

Requirements:

- Node.js 20.19+ or 22.12+ (Node 24 recommended)
- pnpm 12 (`corepack enable && corepack prepare pnpm@12.15.0 --activate`)
- Rust stable with `clippy` and `rustfmt`
- Tauri platform prerequisites (<https://v2.tauri.app/start/prerequisites/>)
- Two machines (or a VM) for end-to-end testing

```bash
git clone https://github.com/OPBR/sys2sys.git
cd sys2sys
pnpm install
pnpm tauri:dev
```

If `cargo` is not on your PATH after installing Rust with rustup:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

## Quality gates

```bash
pnpm check
cd src-tauri
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --lib
```

`pnpm check` runs TypeScript type checking, oxlint, oxfmt and secretlint. Lefthook runs fast checks on commit and the full check before push. CI runs the same gates plus the docs build.

## Project layout

- `src/` — React UI and input/canvas handling
- `src-tauri/src/` — Rust host/viewer engine, crypto, protocol, capture, input
- `docs/` — VitePress documentation
- `.github/` — CI and issue/PR templates

Please keep protocol, crypto, capture and input changes covered by tests where practical. Changes to the wire protocol must update `docs/architecture/protocol.md` and the protocol version when they are breaking.

## Commit messages

Use [Conventional Commits](https://www.conventionalcommits.org/):

```text
feat(host): add clipboard text sync
fix(viewer): release modifiers on window blur
docs: clarify macOS permission reset
chore(ci): cache cargo registry
```

Keep commits focused. Do not commit generated build output, logs, credentials, signing material, or user data.

## Pull requests

1. Fork the repository and create a branch from `main`.
2. Make the change and add/update tests and documentation.
3. Run the quality gates above.
4. Open a PR describing the motivation, implementation, and platforms tested.

PR checklist:

- [ ] `pnpm check` passes
- [ ] Rust fmt, clippy and tests pass
- [ ] Tested on at least one real macOS ↔ Windows pair for behavior changes
- [ ] Documentation updated
- [ ] No PINs, IP addresses, device names, logs, certificates or tokens included
- [ ] Security fixes do not disclose exploit details before a coordinated release

## Security issues

Do **not** open a public issue for a vulnerability. Use GitHub's private vulnerability reporting (Security → Report a vulnerability). See [SECURITY.md](SECURITY.md).

## Licensing

Sys2Sys is dual-licensed under MIT OR Apache-2.0. By submitting a contribution, you agree that it is licensed under the same terms (inbound = outbound). No separate CLA is required.

Please also read the repository hygiene rules in [docs/development/repository-policy.md](docs/development/repository-policy.md).
