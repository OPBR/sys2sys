# 贡献指南

感谢你愿意参与 Sys2Sys。本文是仓库根目录 `CONTRIBUTING.md` 的中文摘要；以根目录文件为准。

## 行为准则

参与本项目即表示同意遵守[行为准则](/project/code-of-conduct)。请保持尊重、建设性和耐心。

## 开发流程

1. Fork 仓库并从 `main` 创建分支，例如 `feat/clipboard-sync`。
2. 安装依赖：`pnpm install`。
3. 修改代码，补充必要测试与文档。
4. 运行质量检查：

```bash
pnpm check
cd src-tauri && cargo fmt --all -- --check && cargo clippy --all-targets -- -D warnings && cargo test --lib
```

5. 提交 PR，说明动机、实现方式与验证平台。

## 提交信息

使用 Conventional Commits：

```text
feat(host): add clipboard text sync
fix(viewer): release modifiers on window blur
docs: clarify macOS permission reset
chore(ci): cache cargo registry
```

- 一个提交只做一件事。
- 不提交生成产物、日志、密钥或签名材料。
- 详细规则见[仓库规范](/development/repository-policy)。

## PR 检查清单

- [ ] `pnpm check` 通过
- [ ] Rust fmt / clippy / tests 通过
- [ ] 至少在一对真实平台（macOS ↔ Windows）上验证相关改动
- [ ] 新增或修改的行为已更新文档
- [ ] 没有提交 PIN、IP、设备名、日志、证书或 Token
- [ ] 涉及安全的修复没有在公开 PR 中提前披露利用细节

## 安全漏洞

不要在公开 Issue 或 PR 中提交漏洞细节。请使用仓库 **Security → Report a vulnerability**，详情见[安全策略](/project/security)。

## 许可证

本项目采用 `MIT OR Apache-2.0` 双许可。提交贡献即表示你同意以相同双许可发布你的贡献（inbound = outbound），无需额外 CLA。
