# 快速开始

Sys2Sys 由同一个桌面应用同时提供“被控端”和“控制端”两种角色。下面用 **Windows 控制 macOS** 举例；反过来的步骤完全对称。

## 环境要求

| 依赖    | 要求                                      |
| ------- | ----------------------------------------- |
| Node.js | 20.19+ 或 22.12+（推荐 Node 24）          |
| pnpm    | 12+，由 `packageManager` 固定版本         |
| Rust    | stable，1.77.2+                           |
| macOS   | 11.0+，Xcode Command Line Tools           |
| Windows | Windows 10/11，MSVC Build Tools，WebView2 |
| 网络    | 两台设备在同一子网；允许局域网互访        |

Tauri 的平台依赖见 [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)。

## 运行与打包

```bash
pnpm install
pnpm tauri:dev      # 开发模式
pnpm tauri:build    # 生成安装包
```

产物位于 `src-tauri/target/release/bundle/`。Tauri 不支持跨平台交叉编译：Windows 包在 Windows 上构建，macOS 包在 macOS 上构建。

只处理前端：

```bash
pnpm dev            # Vite 开发服务器
pnpm build          # 类型检查 + 生产构建
```

如果新终端找不到 `cargo`，先把它加入 PATH：

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

## macOS 被控端权限

macOS 需要两项系统授权，缺一不可：

1. **辅助功能**：用于把控制端的鼠标和键盘事件注入本机。
   - 系统设置 → 隐私与安全性 → 辅助功能 → 勾选 Sys2Sys。
2. **屏幕录制**：用于采集本机画面。
   - 系统设置 → 隐私与安全性 → 屏幕录制 → 勾选 Sys2Sys。
   - 可以使用应用内的“请求授权”按钮触发系统提示。

授权后**完全退出并重新打开 Sys2Sys**。未公证的构建首次打开如果被 Gatekeeper 拦截，请在 Finder 中右键 Sys2Sys → **打开**。开发模式下权限可能归属于 Terminal / iTerm；如果遇到授权后仍无画面，可以执行 `pnpm tauri:build`，对生成的 `.app` 授权后再运行。

### 升级或重装后权限失效

没有 Apple Developer ID 的 macOS 构建使用 ad-hoc 签名；每次更新后二进制指纹变化，系统可能仍把权限判给旧版本。典型表现是“系统设置里已勾选，但应用仍提示未授权或黑屏”。免费构建无法完全避免这一点，但可以按下面步骤重置：

1. 在应用内「被控端 → macOS 权限」点击「重置权限」并确认。
2. 打开 系统设置 → 隐私与安全性 → **屏幕录制** 和 **辅助功能**，用 `−` 删除旧的 Sys2Sys 条目。
3. 重新添加 `/Applications/Sys2Sys.app` 并勾选。
4. 完全退出并重启应用。

如果希望升级后不再重新授权，需要 Apple Developer ID 签名与公证（付费）；详见[故障排查](/guide/troubleshooting#macos-授权后仍然黑屏--只有壁纸)。

## Windows 被控端权限

Windows 一般不需要额外授权，但首次开启共享时系统会弹出防火墙提示：

- 允许 Sys2Sys 在**专用网络**上通信。
- 如果使用公共网络配置，请手动添加允许规则，或切换到专用网络。
- 被控端以当前用户权限运行，无法操作 UAC 安全桌面。

## 第一次连接

1. 在 macOS 上打开 Sys2Sys，进入「被控端」，完成权限授权。
2. 点击「开始共享」。界面会显示 6 位 PIN 和本机地址。
3. 在 Windows 上进入「控制端」。设备应出现在“附近的设备”中。
4. 选择设备，输入 PIN，点击“开始控制”。
5. 看到远端画面后，点击画面即可控制；工具栏可切换键盘捕获、全屏与断开。

如果设备没有自动出现，在“手动连接”中填写 `IP:端口`，例如 `192.168.1.23:45871`。

## 配置与数据

- macOS：`~/Library/Application Support/sys2sys/settings.json`
- Windows：`%APPDATA%\sys2sys\settings.json`

配置只包含设备名称、设备 ID、监听端口、默认画质与首选显示器。删除该文件即可恢复默认设置。Sys2Sys 没有遥测，也不会把画面或输入发送到任何云端服务。

## 验证安装

```bash
pnpm check
cd src-tauri
cargo test --lib
```

接下来阅读[使用说明](/guide/usage)，或了解[安全模型](/architecture/security)。
