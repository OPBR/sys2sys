# 发布与签名

## 版本号

版本号同时存在于：

- `package.json` → `version`
- `src-tauri/tauri.conf.json` → `version`
- `src-tauri/Cargo.toml` → `version`
- `CHANGELOG.md`

发布前统一修改，并运行：

```bash
pnpm check
cd src-tauri
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --lib
```

## 自动发布（GitHub Actions）

推送 `v*` tag 会触发 `.github/workflows/release.yml`：

```bash
git tag v0.1.0
git push origin v0.1.0
```

流水线会：

1. 校验 `package.json`、`Cargo.toml`、`tauri.conf.json` 与 tag 版本一致；
2. 在 macOS 上构建 Universal `.dmg`（Apple Silicon + Intel）；
3. 在 Windows 上构建 x64 NSIS `.exe`；
4. 生成 `SHA256SUMS.txt`；
5. 创建 **draft prerelease** 并上传产物。

检查产物后发布：

```bash
gh release edit v0.1.0 --draft=false
```

当前构建未签名、未公证；发布说明中必须保留 Gatekeeper / SmartScreen 提示。签名与公证材料只能存放在本机 Keychain 或 CI Secret 中。

## 构建

```bash
pnpm tauri:build
```

产物在 `src-tauri/target/release/bundle/`：

- macOS：`.app`、`.dmg`
- Windows：`.msi` / `.exe`（取决于安装器配置）

Tauri 无法交叉编译。要发布两个平台，需要在 macOS 与 Windows 上分别构建。

## 代码签名与公证

### macOS

- 使用 Apple Developer ID Application 证书签名。
- 启用 Hardened Runtime。
- 使用 `notarytool` 提交公证，并 staple 到 `.app` / `.dmg`。
- 证书、私钥、App Store Connect API Key、专用密码都只能放在本机 Keychain 或 CI Secret 中。

### Windows

- 使用受信任的代码签名证书（EV 或 OV）对 `.msi` / `.exe` 签名。
- 证书密码放入 CI Secret；签名后在干净 Windows 机器上验证 SmartScreen 行为。

### Tauri updater（如启用）

- 私钥（例如 `~/.tauri/sys2sys.key`）**绝不提交**。
- 公钥可以写入 `tauri.conf.json`。
- 私钥放入 CI Secret，并限制 workflow 权限。

## 产物校验

为每个平台生成校验和：

```bash
shasum -a 256 <artifact>
```

把校验和与发布说明一起放到 GitHub Release。不要上传调试符号、构建日志或包含本地路径的文件。

## GitHub Release 清单

- [ ] 版本号在四处一致
- [ ] CHANGELOG 已更新
- [ ] `pnpm check` 通过
- [ ] Rust fmt / clippy / tests 通过
- [ ] macOS 与 Windows 均完成真机连接测试
- [ ] 安装包已签名（如对外分发）
- [ ] 校验和已生成
- [ ] Release Notes 不包含内部地址、PIN 或个人信息
- [ ] 没有提交任何证书、私钥或 Token

## 签名材料存放

| 材料               | 存放                                  |
| ------------------ | ------------------------------------- |
| Apple 证书 + 私钥  | 本机 Keychain / CI Secret（临时导入） |
| 公证 API Key       | CI Secret                             |
| Windows 证书       | 本机证书存储 / CI Secret              |
| Tauri updater 私钥 | 密码管理器 / CI Secret                |
| 发布 Token         | GitHub Actions Secret                 |

详细规则见[仓库规范](/development/repository-policy)。

## 当前状态

仓库尚未内置自动化发布 workflow。首次发布建议手动构建并核对产物；等签名与双平台流程稳定后，再增加受保护的 Release workflow。
