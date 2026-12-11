# 开发环境

## 依赖

- Node.js 20.19+ / 22.12+（推荐 24）
- pnpm 12（`corepack enable && corepack prepare pnpm@12.15.0 --activate`）
- Rust stable + clippy + rustfmt（`rust-toolchain.toml` 会提示安装）
- Tauri 2 平台依赖：
  - macOS：Xcode Command Line Tools
  - Windows：MSVC Build Tools + WebView2
- 两台设备或虚拟机用于联调；单机无法完整验证远程控制。

## 初始化

```bash
git clone <repository-url> sys2sys
cd sys2sys
corepack enable
pnpm install
```

`pnpm install` 会执行 `prepare` 脚本安装 lefthook Git hooks。

如果刚通过 rustup 安装 Rust 且没有修改 shell 配置：

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

## 常用命令

| 命令                          | 作用                                          |
| ----------------------------- | --------------------------------------------- |
| `pnpm tauri:dev`              | 启动 Tauri 开发应用（同时启动 Vite）          |
| `pnpm dev`                    | 仅启动 Vite，前端在浏览器中无法调用 Tauri API |
| `pnpm build`                  | 类型检查 + 前端生产构建                       |
| `pnpm check`                  | 类型检查 + oxlint + oxfmt + secretlint        |
| `pnpm lint` / `pnpm lint:fix` | oxlint 检查 / 自动修复                        |
| `pnpm fmt` / `pnpm fmt:check` | oxfmt 写入 / 检查                             |
| `pnpm secrets`                | 扫描潜在的密钥与凭据                          |
| `pnpm docs:dev`               | 文档站点开发服务器                            |
| `pnpm docs:build`             | 构建静态文档到 `docs/.vitepress/dist`         |
| `pnpm icon`                   | 由脚本生成图标源文件并调用 `tauri icon`       |

Rust：

```bash
cd src-tauri
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test --lib
```

## 目录

```text
src/                 React 前端
src-tauri/src/       Rust 后端与会话
docs/                VitePress 文档站点
scripts/             图标生成等开发脚本
.github/             CI、Issue/PR 模板
```

更细的模块职责见[架构总览](/architecture/overview)。

## 平台注意事项

### macOS

- 屏幕录制与辅助功能权限绑定到应用身份。开发模式下可能归属 Terminal / iTerm。
- 授权后完全退出并重启应用。
- `pnpm tauri:build` 生成 `.app` 后对其授权，身份更稳定。
- 采集与注入需要真实桌面会话，CI 无法验证画面内容。

### Windows

- 首次监听端口会触发防火墙提示，允许专用网络。
- 以当前用户权限运行，UAC 安全桌面无法控制。
- 在 Windows 上构建生成的安装包才能覆盖 Windows 用户。

### 跨平台验证

改动协议、采集或输入后，至少验证：

1. macOS → Windows
2. Windows → macOS
3. PIN 错误、主机正忙、断开重连
4. 键盘释放与 Command/Ctrl 映射

## 文档站点

```bash
pnpm docs:dev
```

构建产物在 `docs/.vitepress/dist`。部署方式见[文档部署](/development/deployment)。

## 提交前

```bash
pnpm check
cd src-tauri && cargo fmt --all -- --check && cargo clippy --all-targets -- -D warnings && cargo test --lib
```

并阅读[仓库规范](/development/repository-policy)，确认没有提交任何密钥、签名材料或用户数据。
