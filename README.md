# Sys2Sys

局域网内的双向远程控制工具：**Windows 控制 macOS，macOS 控制 Windows**。

两台设备连在同一个局域网（同一个路由器 / Wi-Fi / 交换机）时，Sys2Sys 会自动发现彼此。被控端开启共享后显示 6 位配对 PIN，控制端输入 PIN 即可看到对方屏幕并用本机的鼠标键盘操作对方。

项目名取自目录名 `sys2sys`，技术栈为 **Tauri 2 + TypeScript + React + Vite + Rust**。

---

## 功能

- **双向控制**：Windows ↔ macOS 使用同一套程序，界面内切换“被控端 / 控制端”。
- **局域网自动发现**：通过 mDNS（`_sys2sys._tcp.local.`）广播与发现设备，也支持手动输入 IP:端口。
- **屏幕共享**：Rust 侧采集屏幕 → JPEG 编码 → 加密传输 → 控制端 Canvas 渲染，默认 15 fps / 1280 px，可实时调节帧率、宽度与质量。
- **远程输入**：鼠标移动/按键/滚轮、键盘按键（含 Ctrl / Alt / Shift / Command 组合键）、特殊键与 F1–F20。跨系统时自动映射主修饰键：在 Mac 上按 Command 等价于 Windows 的 Ctrl，反之亦然。
- **端到端加密**：X25519 临时密钥协商 + HKDF-SHA256 + ChaCha20-Poly1305，所有控制消息与画面帧均加密；PIN 用于认证握手，防止同网段中间人。
- **PIN 保护**：每次开启共享生成新的 6 位 PIN；连续 5 次错误自动更换。
- **macOS 权限引导**：检测辅助功能与屏幕录制授权，提供跳转系统设置与授权请求。
- **单控制端**：同一时间只允许一台控制端连接，避免输入冲突。

## 界面预览

侧边栏包含“被控端 / 控制端 / 设置”三个页面：

- 被控端：权限检查、共享开关、PIN 大号展示、可复制地址、已连接设备、显示器与画质设置。
- 控制端：附近设备列表、手动连接、PIN 输入弹窗、远程画面与键盘/全屏/断开工具栏。
- 设置：设备名称、监听端口、默认画质与安全说明。

---

## 快速开始

### 环境要求

- **Node.js** 20.19+ 或 22.12+（开发时使用 Node 24 验证通过）
- **pnpm** 12+：推荐通过 Corepack 启用（`corepack enable && corepack prepare pnpm@12.15.0 --activate`）
- **Rust** 1.77.2+（`rustup` 安装 stable 即可）
- **macOS**：Xcode Command Line Tools（`xcode-select --install`）
- **Windows**：MSVC Build Tools + WebView2（Windows 10/11 通常已内置 WebView2）
- 两台设备在同一个局域网内

Tauri 的完整平台依赖见 <https://v2.tauri.app/start/prerequisites/>。

### 开发运行

```bash
pnpm install
pnpm tauri:dev
```

只构建前端、类型检查或运行工程化检查：

```bash
pnpm build             # tsc --noEmit + vite build
pnpm typecheck         # 仅 TypeScript 类型检查
pnpm lint              # oxlint
pnpm fmt               # oxfmt 写入格式化
pnpm check             # typecheck + lint + 格式检查
```

Rust 侧：

```bash
cd src-tauri
cargo check
cargo test --lib
```

### 打包

```bash
pnpm tauri:build
```

产物位于 `src-tauri/target/release/bundle/`。Tauri 不做跨平台交叉编译，Windows 安装包需要在 Windows 上构建，macOS 包在 macOS 上构建。

### 生成图标

图标源文件由脚本生成，再交给 Tauri CLI 生成各平台尺寸：

```bash
pnpm icon
```

### 工程化工具

- **pnpm**：依赖安装与脚本入口，版本由 `packageManager` 固定；`pnpm-workspace.yaml` 中的 `allowBuilds` 显式允许 esbuild / lefthook 的安装脚本。
- **oxlint**：Rust 实现的高速 linter，配置在 `.oxlintrc.json`，启用 TypeScript、React、import、jsx-a11y、promise 等插件。
- **oxfmt**：格式化工具，配置在 `.oxfmtrc.json`，与 EditorConfig 对齐（2 空格、LF、100 列）。
- **lefthook**：`pre-commit` 执行 oxlint、oxfmt 与类型检查；`pre-push` 运行完整 `pnpm check`。
- **EditorConfig / VS Code**：`.editorconfig` 与 `.vscode/` 提供统一缩进、换行与推荐扩展（Oxc、rust-analyzer、Tauri）。
- **GitHub Actions**：`.github/workflows/ci.yml` 在 Linux 上检查前端、在 macOS 上执行 Rust fmt/clippy/test。

提交前建议完整运行：

```bash
pnpm check
cd src-tauri && cargo fmt --all -- --check && cargo clippy --all-targets -- -D warnings
```

---

## 使用方式

假设要用 **Windows 控制 Mac**：

1. 两台电脑都安装并打开 Sys2Sys。
2. 在 Mac 上进入「被控端」，按提示授予：
   - **辅助功能**（用于注入鼠标键盘事件）
   - **屏幕录制**（用于采集画面）
   - 授权后**重启 Sys2Sys**。
3. 点击「开始共享」，Mac 会显示 6 位 PIN 和本机地址（如 `192.168.1.23:45871`）。
4. 在 Windows 上进入「控制端」，在“附近的设备”中选择 Mac；若没有自动发现，在右侧手动输入 `192.168.1.23:45871`。
5. 输入 PIN 并连接，即可看到 Mac 屏幕并操作。
6. 反过来用 Mac 控制 Windows 时步骤完全对称；Windows 一般不需要额外授权，首次监听端口时允许防火墙的“专用网络”访问即可。

控制端工具栏：

- **键盘已捕获 / 未捕获**：切换本机键盘是否发送到远端。远程输入时建议保持开启；本机快捷键 `Ctrl + Alt + Shift + Esc` 可快速释放键盘。
- **全屏**：将远程画面全屏。
- **断开**：结束当前会话。

---

## 架构

```text
┌──────────────────────────── 控制端 (Viewer) ────────────────────────────┐
│  React UI  ── invoke ──▶  Rust 命令  ── mpsc ──▶  TCP 加密通道          │
│     ▲                        │                        │                 │
│     │ Tauri event            │                        │                 │
│  Canvas ◀── JPEG base64 ◀────┴──── 接收循环 ◀──────────┘                 │
└─────────────────────────────────────────────────────────────────────────┘
                                    ▲
                          mDNS 发现 / TCP 45871
                                    ▼
┌──────────────────────────── 被控端 (Host) ──────────────────────────────┐
│  监听/握手 ──▶ 解密输入事件 ──▶ enigo 注入鼠标键盘                       │
│      │                                                                  │
│      └──▶ 采集线程 (xcap) ──▶ 缩放 ──▶ JPEG ──▶ 加密 ──▶ 发送            │
└─────────────────────────────────────────────────────────────────────────┘
```

### 网络协议

- 传输层：TCP，默认端口 **45871**（被占用时自动回退到随机端口，mDNS 会广播实际端口）。
- 分帧：`u32 大端长度 | u8 类型 | payload`，类型为 JSON 控制消息或 JPEG 视频帧。
- 握手（明文 JSON）：
  1. 被控端发送 `server_hello`：设备信息、X25519 临时公钥、16 字节 salt、显示器列表。
  2. 控制端生成临时密钥，发送 `auth`：自己的公钥 + `HMAC-SHA256(PIN, 握手上下文)`。
  3. 被控端验证后回 `auth_ok`，附带主机侧证明；控制端验证主机同样知道 PIN。
  4. 双方用 X25519 共享秘密 + HKDF-SHA256 派生 64 字节会话密钥，之后所有帧使用 ChaCha20-Poly1305 加密（每个方向独立密钥与单调递增 nonce）。
- 心跳：控制端每 2 秒发 `ping`，主机回 `pong`，UI 显示 RTT。
- 画面：被控端采集线程以目标帧率抓屏、缩放、JPEG 编码；发送队列满时直接丢帧，保证输入不被视频积压阻塞。

### 目录结构

```text
sys2sys/
├── src/                        # React + TypeScript 前端
│   ├── App.tsx                 # 窗口框架、Tab、全局事件与状态
│   ├── components/             # 被控端/控制端/权限/画质/远程画面/设置
│   ├── hooks/useHostTools.ts   # 权限轮询、mDNS 发现
│   ├── lib/                    # IPC 封装、帧总线、键位/格式化工具
│   └── styles.css              # 全量 UI 样式（深色、响应式）
├── src-tauri/
│   ├── src/
│   │   ├── crypto.rs           # X25519 / HKDF / ChaCha20-Poly1305
│   │   ├── protocol.rs         # 分帧、消息与输入事件定义
│   │   ├── host.rs             # 被控端：监听、握手、采集、输入注入
│   │   ├── viewer.rs           # 控制端：握手、接收画面、发送输入
│   │   ├── capture.rs          # xcap 采集 + JPEG 编码
│   │   ├── input.rs            # enigo 键鼠注入与 DOM code 映射
│   │   ├── discovery.rs        # mDNS 浏览与设备列表事件
│   │   ├── permissions.rs      # macOS TCC 权限检测/跳转
│   │   ├── settings.rs         # 持久化配置
│   │   ├── commands.rs         # Tauri 命令
│   │   └── state.rs            # 全局共享状态
│   ├── tauri.conf.json
│   └── capabilities/default.json
├── .github/workflows/ci.yml    # 前端 + Rust CI
├── .oxlintrc.json              # oxlint 规则
├── .oxfmtrc.json               # oxfmt 格式配置
├── lefthook.yml                # Git hooks
├── pnpm-workspace.yaml         # pnpm 设置与构建脚本白名单
├── rust-toolchain.toml         # Rust stable + clippy/rustfmt
├── scripts/make-icon.mjs       # 纯 Node 生成 1024px 图标源文件
└── package.json
```

### 关键实现说明

- **屏幕采集（xcap）**：每个会话启动独立采集线程；显示器切换、帧率/画质修改通过共享配置实时生效。
- **输入注入（enigo）**：独立线程懒初始化引擎，失败时会通过 `app-notice` 提示权限问题；维护按下键集合，断开或释放键盘时统一抬起，避免远端卡键。
- **键位映射**：前端发送 DOM `code`、`key` 与修饰键位掩码。普通字符优先使用 `key`（正确处理 Shift 符号），带 Ctrl/Alt/Command 时使用物理键基础字符（保证 `Ctrl+C` 等快捷键）。
- **画面传输**：JPEG 经 Tauri 事件以 base64 传给前端，前端用 `createImageBitmap` 解码到 Canvas；解码忙时只保留最新一帧，不会累积延迟。
- **视频不经过 React state**：帧总线（`src/lib/frames.ts`）使用订阅回调，避免每秒十余次整页重渲染。

---

## 安全模型

- 所有画面与控制流量只在本机与对端之间传输，**不连接任何云端服务器**。
- 会话密钥来自双方每次连接新生成的 X25519 临时密钥，具备前向保密性。
- PIN 不参与密钥派生，只用于认证握手（HMAC）；即使 PIN 被猜到，没有私钥也无法解密历史流量。
- 控制端会验证主机的 HMAC 证明，防止同网段攻击者冒充被控端。
- 连续 5 次 PIN 错误后自动更换 PIN；每次仅允许一个控制端。
- PIN 为 6 位数字，设计目标是“人在旁边看屏幕输入”的便利性与局域网内的基本防护，不适合作为对抗强算力在线爆破的唯一屏障。请仅在可信局域网使用。

已知安全边界：

- 没有持久设备身份/TOFU，首次连接的信任完全依赖 PIN。
- mDNS 广播会暴露设备名称、操作系统与版本等元数据。
- 应用未签名/未公证时，macOS Gatekeeper 可能要求右键“打开”；正式分发应做签名与公证。
- 被控端以当前用户权限运行，无法操作 macOS 登录窗口、Windows UAC 安全桌面等受保护界面。

---

## 已知限制与路线图

当前版本是**可用的 MVP**，以下能力尚未实现：

- 视频使用 JPEG over TCP，尚未接入 WebRTC / H.264 / 硬件编码；高帧率与大分辨率下 CPU 占用较高。
- 暂无音频传输、剪贴板同步、文件传输。
- 键盘以物理键位为主，输入法/中日韩组合输入尚不完善；非 QWERTY 布局的符号可能需要调整。
- 暂无多控制端、会话录制、权限分级。
- 多显示器输入坐标在混合 DPI 环境下可能需要微调。

建议的后续迭代：

1. 将视频通道迁移到 WebRTC（VP8/H.264），输入保留独立低延迟 TCP/QUIC 通道。
2. 增加剪贴板文本同步与文件拖拽传输。
3. 使用平台键码表（macOS virtual keycode / Windows scancode）实现精确键位映射。
4. 设备指纹 + 首次信任（TOFU）与“已配对设备”管理。
5. 显示器级坐标映射与 Windows Per-Monitor DPI 适配。

---

## 常见问题

**控制端搜不到设备？**

- 确认两台设备在同一子网，且被控端已点击“开始共享”。
- 某些路由器/访客 Wi-Fi 会启用 AP 隔离，禁止客户端互访；改用同一交换机或关闭隔离。
- 允许防火墙对“专用网络”的入站访问；macOS 首次监听时也可能弹出防火墙提示。
- 直接使用“手动连接”，输入被控端界面显示的 `IP:端口`。

**macOS 上画面全黑 / 只有桌面壁纸？**

- 在“系统设置 → 隐私与安全性 → 屏幕录制”中勾选 Sys2Sys，然后**完全退出并重启应用**。
- 开发模式下权限可能归属 Terminal/iTerm；也可以先 `pnpm tauri:build` 生成 .app，再对 .app 授权，身份更稳定。

**鼠标键盘没有反应？**

- 检查“辅助功能”授权；授权后需重启应用。
- 在控制端确认工具栏显示“键盘已捕获”。
- UAC 弹窗、锁屏、登录界面无法被远程控制。

**连接提示“主机正忙”？**

- 被控端同一时间只允许一个控制端，先在另一台设备上断开。

**画面卡顿？**

- 降低帧率/画面宽度/JPEG 质量；优先使用有线网络或 5 GHz Wi-Fi。
- 视频与输入共用一条 TCP 连接，网络较差时输入可能受视频帧影响；后续会拆分通道。

**端口被占用？**

- 默认 45871 不可用时应用会自动选择随机端口，并在界面与 mDNS 中显示实际端口。

---

## 配置位置

- macOS：`~/Library/Application Support/sys2sys/settings.json`
- Windows：`%APPDATA%\sys2sys\settings.json`

包含设备名称、设备 ID、监听端口、默认画质与首选显示器。删除该文件即可恢复默认设置（设备 ID 会重新生成）。

---

## 开发说明

- 前端通过 `src/lib/ipc.ts` 统一封装 Tauri `invoke`，事件名集中在 `App.tsx` 与各模块中。
- 后端命令全部注册在 `src-tauri/src/lib.rs` 的 `generate_handler!`。
- Rust 侧新增事件时，同步在 `src/types.ts` 补充类型，避免前后端字段漂移。
- 当前 Cargo 依赖固定为验证过的 API 版本（enigo 0.3、xcap 0.4、mdns-sd 0.12 等），升级前请先阅读对应版本的 changelog。
- Rust 单元测试覆盖 PIN 生成、X25519 协商一致性、会话加解密与角色证明：

```bash
cd src-tauri && cargo test
```
