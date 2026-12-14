# 更新日志

本页是 `CHANGELOG.md` 的中文摘要；完整版本以仓库根目录文件为准。

## 0.1.2 — 2026-12-14

### 修复

- 修复会话随机断开。此前两端用 1 秒超时轮询 `read_secure`，超时后重新发起读取；`read_exact` 不是可取消安全的，大视频帧读到一半被取消会丢掉已读字节，导致加密帧边界错乱。现在读取使用终止性的 15 秒存活超时，帧不会在中途被取消。
- 写入增加 10 秒超时，避免对端停止读取时任务永久卡住。
- 短暂断线（被控端休眠、Wi-Fi 抖动等）后自动重连，最多 5 次、间隔 2 秒；PIN、协议或身份错误不会重试。
- 共享/控制期间阻止系统与显示器休眠，避免机器睡眠造成“无故断开”。
- Release 构建改用 `panic = "unwind"`，单个采集或注入任务 panic 不再终止整个应用；panic 的线程会干净地结束当前会话，被控端即使在展开过程中也会释放单会话占位。

### 变更

- 视频帧改走本机回环二进制 WebSocket，Tauri 事件保留为自动回退，降低 base64/JSON 开销。
- 回环视频帧使用引用计数的 `Bytes`，避免每帧复制整张 JPEG。
- 默认画质提升到 1920 px / JPEG 75，缩放算法改为 Lanczos3，文字更清晰。
- 全屏改用 Tauri 窗口全屏 API，并隐藏侧栏/顶栏，让远程画面真正铺满。

## 0.1.1 — 2026-12-11

### 修复

- 修复 macOS 键盘注入导致的崩溃。enigo 的 `Key::Unicode` 会在后台线程调用 HIToolbox/TSM，触发主队列断言并终止应用；现在 macOS 改用虚拟键码 `Key::Other`。

### 变更

- macOS Bundle ID 改为 `xyz.opbr.sys2sys`，避免旧 ad-hoc 构建留下的 TCC 记录冲突。已有安装需要重新给新 App 授权屏幕录制与辅助功能。

## 0.1.0 — 2026-12-11

首个公开 alpha 版本。

### 新增

- 自动 GitHub Release 流水线：tag 触发，构建 macOS Universal `.dmg` 与 Windows x64 `.exe`，生成 SHA-256 校验文件。
- 版本一致性检查：`package.json`、`Cargo.toml`、`tauri.conf.json` 与 tag 必须一致。
- 在线文档：<https://sys2sys.opbr.xyz>。
- Windows ↔ macOS 双向远程控制，同一应用内切换被控端/控制端。
- mDNS 自动发现（`_sys2sys._tcp.local.`）与手动 IP:端口连接。
- 屏幕采集（xcap）、缩放、JPEG 编码与 Canvas 渲染。
- 鼠标、滚轮、键盘注入（enigo），Command ↔ Ctrl 跨系统映射。
- X25519 临时密钥协商、HKDF-SHA256、ChaCha20-Poly1305 端到端加密。
- 6 位 PIN 配对，连续 5 次失败自动更换；单控制端。
- macOS 辅助功能/屏幕录制权限检测与系统设置跳转。
- 画质（帧率、宽度、JPEG 质量）实时调节。
- 深色中文界面与响应式布局。
- pnpm、oxlint、oxfmt、lefthook、secretlint、VitePress 文档站点与 CI。

### 安全

- PIN 不参与会话密钥派生，仅用于 HMAC 挑战。
- 每个方向独立会话密钥与 nonce 计数器，AEAD 校验失败立即断开。
- 帧长度上限、握手超时、视频有界队列与丢帧策略。
- 仓库默认忽略环境变量、证书、私钥与签名材料。

### 已知限制

- 视频为 JPEG over TCP，未接入 WebRTC/硬件编码。
- 无剪贴板、音频、文件传输、会话录制。
- 无持久设备身份/TOFU。
- 输入法组合输入与非 QWERTY 布局尚需完善。
- Windows 构建尚未加入 CI，需在 Windows 上手动验证。
