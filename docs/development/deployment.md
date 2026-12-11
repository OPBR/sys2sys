# 文档部署（Vercel）

文档站点使用 VitePress，构建为纯静态文件。

**生产站点：** <https://sys2sys.opbr.xyz>

仓库根目录的 `vercel.json` 已包含安装、构建命令与输出目录。

## 方式一：Vercel Dashboard（推荐）

1. 把仓库推送到 GitHub / GitLab / Bitbucket。
2. 在 Vercel 新建项目并导入仓库。
3. 设置：
   - **Root Directory**：仓库根目录（不要设为 `docs`，依赖与锁文件在根目录）
   - **Framework Preset**：Vite（或 Other）
   - **Install Command**：`pnpm install --frozen-lockfile`
   - **Build Command**：`pnpm run docs:build`
   - **Output Directory**：`docs/.vitepress/dist`
   - **Node.js Version**：24+
4. 点击 Deploy。之后的每次 push 会自动部署；PR 会生成 Preview Deployment。

> **自动部署检查**：Vercel 项目 `sys2sys` 当前可能尚未连接 GitHub 仓库；未连接时 `docs/` 的改动不会自动部署。连接入口：
>
> <https://vercel.com/opbr1s-projects/sys2sys/settings/git>
>
> 选择 GitHub → 授权/安装 Vercel GitHub App 并授予 `OPBR/sys2sys` 访问权限 → 选择仓库。连接完成后，推送到 `main` 的文档改动会自动生产部署，PR 会生成 Preview Deployment。
>
> 如果无法使用 GitHub App，也可以使用 `VERCEL_TOKEN` 在 GitHub Actions 中部署；Token 必须放在 Actions Secret 中，绝不能提交到仓库。

`vercel.json` 已经声明了 Install / Build / Output，Dashboard 中通常无需重复填写。

## 方式二：Vercel CLI

```bash
pnpm dlx vercel login
pnpm run docs:deploy
```

`docs:deploy` 等价于 `pnpm dlx vercel@latest --prod`。

首次执行会询问项目名与目录；项目名建议 `sys2sys`。CLI 会在本地生成 `.vercel/`，该目录已被 `.gitignore` 忽略，**不要提交**。

CI 中如需自动部署，使用 Vercel 提供的 Token 作为 GitHub Actions Secret，不要把 Token 写入仓库或文档。

## 自定义域名

生产域名：<https://sys2sys.opbr.xyz>

- Vercel 项目已添加该域名；旧的 `sys2sys.vercel.app` 仍可访问，但公开链接统一使用自定义域名。
- 域名 DNS 由 Cloudflare 托管。如果 `vercel domains verify sys2sys.opbr.xyz` 提示未验证，请在 Cloudflare 将 `sys2sys` 记录指向 Vercel 推荐的 CNAME `cname.vercel-dns.com`，或在 Vercel 的 Domain Connect 流程中自动应用推荐记录。
- VitePress 的 `sitemap.hostname`、`og:url`、`og:image` 与 README 链接均使用该正式域名。

## 构建产物

```bash
pnpm docs:build
# 输出：docs/.vitepress/dist
```

本地预览：

```bash
pnpm docs:preview
```

## 常见问题

**构建时报错找不到 vitepress**

确认 Vercel 使用仓库根目录，并执行了 `pnpm install`；`vitepress` 是根 `package.json` 的 devDependency。

**构建成功但页面 404**

检查 Output Directory 是否为 `docs/.vitepress/dist`，以及 `cleanUrls` 是否与访问路径匹配。

**依赖安装失败**

确认 Node 版本 >= 20.19，pnpm 12 可用，且仓库包含 `pnpm-lock.yaml`。CI 与 Vercel 都使用 `--frozen-lockfile`，锁文件必须是最新的。

**预览环境与生产环境不一致**

Vercel 会为每个 PR 创建独立 Preview URL；确认环境变量（本项目不需要）与 Node 版本一致。

## 安全

- 文档站点不包含应用数据、不连接后端。
- 不要在任何文档、示例或截图中放入真实 IP、PIN、设备名或个人信息。
- `.vercel/` 与部署 Token 永远不提交。
