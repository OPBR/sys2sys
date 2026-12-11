# 仓库规范：哪些可以提交，哪些不能

开源仓库一旦推送，历史就很难彻底删除。请把“能否提交”当作安全边界，而不是风格问题。

## 可以提交

| 内容           | 说明                                                                                               |
| -------------- | -------------------------------------------------------------------------------------------------- |
| 源代码         | `src/`、`src-tauri/src/`                                                                           |
| 构建与工具配置 | `package.json`、`Cargo.toml`、`tsconfig.json`、`vite.config.ts`、`.oxlintrc.json`、`.oxfmtrc.json` |
| 锁文件         | `pnpm-lock.yaml`、`src-tauri/Cargo.lock`                                                           |
| 文档与图片     | `README`、`docs/`、架构图、不含敏感信息的截图                                                      |
| 许可证与声明   | `LICENSE-MIT`、`LICENSE-APACHE`、`NOTICE`                                                          |
| 图标           | `src-tauri/icons/` 中由项目生成或拥有授权的资源                                                    |
| CI 与模板      | `.github/` 中不含真实凭据的配置                                                                    |
| 示例配置       | 仅包含占位符、明确标注“example”的配置                                                              |

## 绝对不能提交

| 内容           | 示例                                                                                     |
| -------------- | ---------------------------------------------------------------------------------------- |
| 环境变量文件   | `.env`、`.env.local`、`.env.production`（含真实值）                                      |
| 代码签名证书   | `*.p12`、`*.pfx`、`*.cer`、`*.der`                                                       |
| 私钥           | `*.pem`、`*.key`、SSH 私钥、Tauri updater 私钥                                           |
| 签名配置文件   | `*.mobileprovision`、`*.provisionprofile`、`*.jks`、`*.keystore`                         |
| 平台凭据       | Apple ID 专用密码、App Store Connect API Key、Windows 签名密码                           |
| 云凭据         | Vercel Token、GitHub Token、AWS/GCP/Azure 密钥                                           |
| 本地应用状态   | `~/Library/Application Support/sys2sys/settings.json`、`%APPDATA%\sys2sys\settings.json` |
| 日志与崩溃转储 | 可能包含本地 IP、设备名、用户名、路径                                                    |
| 抓包与录屏     | 可能包含 PIN、屏幕内容、输入内容                                                         |
| 用户数据       | 任何真实姓名、邮箱、公司、客户数据、屏幕截图                                             |
| 构建产物       | `dist/`、`target/`、`src-tauri/gen/`、`docs/.vitepress/dist/`                            |
| 依赖目录       | `node_modules/`                                                                          |
| CLI 状态       | `.vercel/`、本地缓存                                                                     |

`.gitignore` 已经覆盖大部分路径，但**它不是安全边界**。`git add -f` 可以绕过它，历史中的文件也不会因为后来加入 ignore 而消失。

## 密钥应该放在哪里

| 密钥                   | 存放位置                                              |
| ---------------------- | ----------------------------------------------------- |
| macOS 开发者证书与私钥 | 本机 Keychain / CI Secret（base64 导入临时 Keychain） |
| macOS 公证凭据         | CI Secret 或本机 Keychain；不要写入仓库               |
| Windows 代码签名证书   | 本机证书存储 / CI Secret                              |
| Tauri updater 私钥     | 密码管理器 / CI Secret；公钥可以提交                  |
| Vercel Token           | 本机 `~/.vercel` 或 CI Secret                         |
| GitHub Token           | GitHub Actions Secret / 本机凭据管理器                |
| 应用运行时配置         | 用户本机的配置目录，不进入仓库                        |

本项目当前**不需要任何运行时环境变量**。文档站点也没有服务端环境变量。

## 提交前检查

```bash
git status
git diff --cached
pnpm run secrets
```

建议定期扫描历史：

```bash
# 查找疑似私钥、令牌、密码
git grep -nE 'BEGIN (RSA |EC |OPENSSH )?PRIVATE KEY|ghp_|github_pat_|xox[baprs]-|AKIA[0-9A-Z]{16}' $(git rev-list --all) -- . 2>/dev/null | head

# 查找曾经出现过的敏感路径
git log --all --name-only --pretty=format: | sort -u | grep -Ei '\.env|\.p12|\.pfx|\.pem|\.key|provision|keystore'
```

可选工具：`gitleaks`、`trufflehog`。CI 已经运行 secretlint；GitHub 仓库建议同时启用 **Secret scanning** 与 **Push protection**。

## 如果已经泄露

1. **先吊销/轮换**：证书、Token、密码立即失效；不要只删除文件。
2. **评估影响**：哪些凭据、谁能访问、是否已被使用。
3. **清理历史**：使用 `git filter-repo` 或 BFG 重写历史，然后强制推送。
4. **通知协作者**：强制推送会改变提交哈希，需要所有人重新同步。
5. **复盘**：补充 ignore 规则、扫描规则与 CI 检查。
6. 如果涉及用户数据或安全漏洞，按[安全策略](/project/security)私下报告。

## 许可证与依赖

- 原创代码按 `MIT OR Apache-2.0` 双许可发布。
- 新增依赖必须保留其许可证与版权声明，不得引入与项目许可证不兼容的代码。
- 不要复制来源不明的代码片段、图片、字体或图标。
- 生成的图标、架构图与文档图片必须是自绘或拥有明确授权。

## GitHub 仓库建议设置

- 启用 **Private vulnerability reporting**。
- 启用 **Secret scanning** 与 **Push protection**。
- 保护 `main`：要求 PR、至少一次审核、CI 通过、禁止强制推送。
- 启用 Dependabot alerts 与 security updates。
- 只给必要人员写权限；发布签名密钥只放在受保护的 CI Secret 中。
- 在仓库描述、Topics、Social preview 中使用公开信息，不要放个人联系方式或内部地址。

## 大文件与二进制

- 图标与架构图可以提交；安装包、录屏、抓包不要提交。
- 如需分发安装包，使用 GitHub Releases，而不是写入 Git 历史。
- 单文件建议小于 5 MiB；超过时先确认是否必要，并考虑 Git LFS。

## 文档站点

- Vercel 只托管静态文档，不接触应用数据。
- 部署 Token 不进入仓库；`.vercel/` 已在 `.gitignore` 中。
- 文档中的示例 IP、设备名、PIN 必须是虚构值。
