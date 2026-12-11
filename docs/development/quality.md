# 质量检查

项目把检查分成四层：类型、Lint、格式、密钥扫描；Rust 侧由 cargo 负责。

## 前端

```bash
pnpm typecheck   # tsc --noEmit
pnpm lint        # oxlint
pnpm fmt         # oxfmt 写入
pnpm fmt:check   # oxfmt 检查
pnpm secrets     # secretlint
pnpm check       # 以上全部依次执行
```

### oxlint

- 配置：`.oxlintrc.json`
- 启用插件：TypeScript、unicorn、oxc、react、import、jsx-a11y、promise
- 类别：correctness = error，suspicious / perf = warn
- JSX 运行时使用自动转换，因此关闭 `react/react-in-jsx-scope`

新增规则前先确认不会与现有代码风格冲突。对确属误报的规则，使用带原因的 `// oxlint-disable-next-line`，不要整类关闭。

### oxfmt

- 配置：`.oxfmtrc.json`
- 100 列、2 空格、LF、双引号、尾逗号、保留 Markdown 段落不重排
- 与 `.editorconfig` 对齐；VS Code 推荐 Oxc 扩展
- `pnpm fmt` 会格式化 `src/`、`docs/`、配置文件与脚本；`src-tauri/**`、README、锁文件与生成产物被忽略

### secretlint

- 配置：`.secretlintrc.json`；忽略规则：`.secretlintignore`
- 扫描源码、文档与配置中的私钥、令牌、云凭据等
- 锁文件、二进制图标、构建产物不扫描
- 密钥扫描只能兜底，不能替代人工检查

## Git hooks

lefthook 在 `pnpm install` 时安装：

- **pre-commit**：对暂存文件运行 oxlint 与 `oxfmt --check`，并运行 `tsc --noEmit`
- **pre-push**：运行完整 `pnpm check`

跳过 hooks 只应作为紧急手段；CI 与维护者仍会执行同等检查。

## Rust

```bash
cd src-tauri
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --lib
```

- `rust-toolchain.toml` 固定 stable 并安装 clippy/rustfmt。
- Clippy 以 `-D warnings` 运行，warning 即失败。
- 单元测试覆盖 PIN 生成、X25519 协商一致性、会话加解密与角色证明。

## 文档

```bash
pnpm docs:build
```

VitePress 构建失败会阻断 CI。新增页面时同时更新 `docs/.vitepress/config.mts` 的 sidebar。

## CI

`.github/workflows/ci.yml`：

- **frontend**（ubuntu）：`pnpm install --frozen-lockfile` → `pnpm check` → `pnpm build` → `pnpm docs:build`
- **rust**（macos）：`cargo fmt --check` → `cargo clippy -D warnings` → `cargo test --lib`

Windows 构建尚未加入 CI；发布前需在 Windows 上手动验证。

## 依赖与版本策略

- `pnpm-lock.yaml` 与 `Cargo.lock` 必须提交，保证可复现构建。
- `package.json` 的 `packageManager` 固定 pnpm 版本。
- 升级 oxlint/oxfmt/VitePress 等工具时，单独提交并确保 `pnpm check` 与文档构建通过。
- 新增依赖前确认许可证与维护状态；不要引入来源不明的二进制包。
