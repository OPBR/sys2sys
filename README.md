<div align="center">

<img src="src-tauri/icons/128x128@2x.png" width="112" alt="Sys2Sys logo" />

# Sys2Sys

**局域网内 Windows ↔ macOS 双向远程控制**

不用云、不用账号、不用公网。两台设备连在同一个局域网，输入 6 位 PIN，即可共享屏幕并互相控制。

[![CI](https://github.com/OPBR/sys2sys/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/OPBR/sys2sys/actions/workflows/ci.yml)
[![Docs](https://img.shields.io/badge/docs-online-2dd4bf)](https://sys2sys.opbr.xyz)
[![Release](https://img.shields.io/github/v/release/OPBR/sys2sys?include_prereleases&sort=semver)](https://github.com/OPBR/sys2sys/releases)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-2dd4bf.svg)](#许可证)
[![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Windows-0ea5e9.svg)](#快速开始)
[![Status](https://img.shields.io/badge/status-alpha-f59e0b.svg)](#项目状态)

**文档**：<https://sys2sys.opbr.xyz> · **发布**：<https://github.com/OPBR/sys2sys/releases>

简体中文 · [English](README.en.md)

</div>

---

> [!IMPORTANT]
> **仅用于你拥有或获得明确授权的设备。** Sys2Sys 是远程控制软件。请勿用于隐蔽监控、未授权访问或任何违法用途。被控端必须由本机用户主动开启共享，PIN 会显示在被控端屏幕上。

> [!WARNING]
> 当前为 **0.1.4 alpha**。协议与 API 可能变化；尚未经过第三方安全审计。请先在非关键设备上验证，再用于重要工作环境。

## 特性

- **真正双向**：同一应用内切换「被控端 / 控制端」，Windows 控制 macOS，macOS 控制 Windows。
- **端到端加密**：X25519 临时密钥协商 → HKDF-SHA256 → ChaCha20-Poly1305；PIN 仅用于认证握手。
- **局域网自动发现**：mDNS 广播与浏览 `_sys2sys._tcp.local.`；也支持手动 `IP:端口`。
- **屏幕共享**：Rust 侧采集、缩放、JPEG 编码，前端 Canvas 渲染；默认 15 fps / 1920 px，可实时调节。
- **完整输入**：鼠标、滚轮、键盘、F1–F20；Command ↔ Ctrl 跨系统映射；失焦自动释放按键。
- **macOS 权限引导**：辅助功能与屏幕录制检测，一键跳转系统设置。
- **无云端、无遥测**：没有账号、没有中继服务器，画面与输入只在两台设备之间传输。
- **可审计**：协议、密码学、采集与注入逻辑全部开源。

## 架构

<div align="center">
  <img src="docs/public/architecture.svg" alt="Sys2Sys 架构图" width="100%" />
</div>

控制端通过 mDNS 发现被控端，使用 PIN 完成 X25519 握手并派生会话密钥；被控端采集屏幕、编码为 JPEG，加密发送；控制端把键鼠事件加密发回，由被控端注入本机桌面。

更详细的设计：

- [架构总览](docs/architecture/overview.md)
- [传输协议](docs/architecture/protocol.md)
- [安全模型](docs/architecture/security.md)

## 快速开始

### 下载预构建包

从 [GitHub Releases](https://github.com/OPBR/sys2sys/releases) 下载最新 alpha 构建：

- **macOS（Universal）**：`.dmg`，同时支持 Apple Silicon 与 Intel
- **Windows（x64）**：`.exe` 安装包
- **校验**：下载 `SHA256SUMS.txt` 后核对文件哈希

当前构建**未签名、未公证**。macOS 如被拦截，请右键应用选择“打开”；Windows SmartScreen 选择“更多信息 → 仍要运行”。正式使用前请先在非关键设备验证。

### 环境要求

| 依赖 | 要求 |
| --- | --- |
| Node.js | 20.19+ 或 22.12+（推荐 24） |
| pnpm | 12+（`corepack enable`） |
| Rust | stable，1.77.2+ |
| macOS | 11.0+，Xcode Command Line Tools |
| Windows | Windows 10/11，MSVC Build Tools，WebView2 |

Tauri 平台依赖见 [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)。

### 运行

```bash
git clone https://github.com/OPBR/sys2sys.git
cd sys2sys
pnpm install
pnpm tauri:dev
```

如果新终端找不到 `cargo`：

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

### 打包

```bash
pnpm tauri:build
```

产物位于 `src-tauri/target/release/bundle/`。Tauri 不支持交叉编译，Windows 包需在 Windows 上构建。

### macOS 被控端权限

1. **辅助功能**：系统设置 → 隐私与安全性 → 辅助功能 → 勾选 Sys2Sys。
2. **屏幕录制**：系统设置 → 隐私与安全性 → 屏幕录制 → 勾选 Sys2Sys。
3. **完全退出并重新打开**应用。

开发模式下权限可能归属 Terminal / iTerm；可以先构建 `.app` 再对应用授权。

> **macOS 升级/重装后提示已授权但仍不生效？** 未使用 Apple Developer ID 的构建是 ad-hoc 签名，每次更新后权限记录可能失效。在应用「被控端 → macOS 权限」点击「重置权限」，再到系统设置中用 `−` 删除旧的 Sys2Sys 条目并重新添加，最后重启应用即可。免费构建每次升级需要重新授权一次；首次打开如被 Gatekeeper 拦截，请右键 → 打开。

Windows 首次开启共享时，请在防火墙提示中允许**专用网络**。

## 使用

1. 在 Mac 上打开「被控端」，完成权限授权，点击「开始共享」。
2. 记下屏幕上的 6 位 PIN 与地址。
3. 在 Windows 上打开「控制端」，选择发现的设备（或手动输入 `IP:端口`）。
4. 输入 PIN，连接后即可看到远端画面并操作。
5. 工具栏可切换键盘捕获、全屏、断开；`Ctrl + Alt + Shift + Esc` 快速释放本机键盘。

完整说明：[使用指南](docs/guide/usage.md) · [故障排查](docs/guide/troubleshooting.md)

## 安全

- 所有流量仅在本机与对端之间传输，无云端中转、无遥测。
- 会话密钥来自每次连接新生成的 X25519 临时密钥，具备前向保密性。
- PIN 不参与密钥派生；主机与控制端互相验证 HMAC 证明，抵御同网段中间人。
- 每个方向独立密钥与 nonce 计数器；AEAD 校验失败立即断开。
- 6 位 PIN、连续 5 次错误自动更换、单控制端；**不要**将端口暴露到公网。

已知边界与威胁模型见[安全模型](docs/architecture/security.md)。安全问题请按[安全策略](SECURITY.md)私下报告，不要开公开 Issue。

## 项目状态

**Alpha**。当前版本已经可以完成局域网内的屏幕共享与键鼠控制。路线图：

- WebRTC / H.264 视频通道，降低 CPU 与延迟
- 剪贴板文本同步、文件传输、音频
- 精确键位表与输入法支持
- 设备身份 / TOFU 与已配对设备管理
- 多显示器混合 DPI 适配
- Windows CI 与签名发布流程

## 开发与质量

```bash
pnpm check        # tsc + oxlint + oxfmt + secretlint
pnpm build        # 前端生产构建
cd src-tauri
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --lib
```

工程化栈：

- **pnpm 12** + `packageManager` 固定版本
- **oxlint** / **oxfmt**：Rust 实现的高速 lint 与格式化
- **lefthook**：pre-commit 与 pre-push 检查
- **secretlint**：提交前扫描密钥与凭据
- **VitePress**：文档站点，可部署到 Vercel
- **GitHub Actions**：前端与 Rust 双端 CI

在线文档：<https://sys2sys.opbr.xyz>

本地预览与构建：

```bash
pnpm docs:dev
pnpm docs:build
```

部署说明见[文档部署](docs/development/deployment.md)。仓库规范、哪些文件可以提交、密钥如何存放，见[仓库规范](docs/development/repository-policy.md)。

## 仓库结构

```text
src/                  React + TypeScript 前端
src-tauri/src/        Rust 会话、协议、采集、输入
docs/                 VitePress 文档站点
scripts/              图标生成等脚本
.github/              CI、Issue/PR 模板、Dependabot
```

## 贡献

欢迎提交 Issue 与 PR。请先阅读 [CONTRIBUTING.md](CONTRIBUTING.md) 与[行为准则](CODE_OF_CONDUCT.md)。

提交前请确认没有包含 PIN、局域网 IP、设备名、日志、证书、私钥或任何用户数据。安全漏洞请使用 GitHub 私密报告。

## 许可证

原创代码采用 **MIT OR Apache-2.0** 双许可发布：

- [LICENSE-MIT](LICENSE-MIT)
- [LICENSE-APACHE](LICENSE-APACHE)
- [NOTICE](NOTICE)

你可以选择其中任意一个许可证。第三方依赖保留各自许可证。

## 商标与免责声明

Sys2Sys 与 Apple Inc.、Microsoft Corporation 无关联。macOS、Windows、Mac 等名称是其各自所有者的商标，仅用于说明兼容性。软件按“原样”提供，不附带任何担保。
