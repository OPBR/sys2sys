// SPDX-License-Identifier: MIT OR Apache-2.0

import { defineConfig } from "vitepress";

export default defineConfig({
  lang: "zh-CN",
  title: "Sys2Sys",
  titleTemplate: ":title · Sys2Sys",
  description: "局域网内 Windows ↔ macOS 双向远程控制，端到端加密，无需云端。",
  cleanUrls: true,
  lastUpdated: true,
  sitemap: { hostname: "https://sys2sys.vercel.app" },
  head: [
    ["meta", { name: "theme-color", content: "#0f766e" }],
    ["meta", { property: "og:type", content: "website" }],
    ["meta", { property: "og:title", content: "Sys2Sys" }],
    [
      "meta",
      {
        property: "og:description",
        content: "局域网内 Windows ↔ macOS 双向远程控制，端到端加密，无需云端。",
      },
    ],
    ["meta", { property: "og:url", content: "https://sys2sys.vercel.app" }],
    ["meta", { property: "og:image", content: "https://sys2sys.vercel.app/logo.png" }],
    ["meta", { name: "twitter:card", content: "summary" }],
    ["link", { rel: "icon", href: "/favicon.png" }],
  ],
  themeConfig: {
    logo: "/logo.png",
    siteTitle: "Sys2Sys",
    socialLinks: [{ icon: "github", link: "https://github.com/OPBR/sys2sys" }],
    editLink: {
      pattern: "https://github.com/OPBR/sys2sys/edit/main/docs/:path",
      text: "在 GitHub 上编辑此页",
    },
    nav: [
      { text: "指南", link: "/guide/getting-started" },
      { text: "架构", link: "/architecture/overview" },
      { text: "安全", link: "/architecture/security" },
      { text: "开发", link: "/development/setup" },
      { text: "项目", link: "/project/contributing" },
    ],
    sidebar: {
      "/guide/": [
        {
          text: "开始使用",
          items: [
            { text: "快速开始", link: "/guide/getting-started" },
            { text: "使用说明", link: "/guide/usage" },
            { text: "故障排查", link: "/guide/troubleshooting" },
          ],
        },
      ],
      "/architecture/": [
        {
          text: "技术设计",
          items: [
            { text: "架构总览", link: "/architecture/overview" },
            { text: "传输协议", link: "/architecture/protocol" },
            { text: "安全模型", link: "/architecture/security" },
          ],
        },
      ],
      "/development/": [
        {
          text: "参与开发",
          items: [
            { text: "开发环境", link: "/development/setup" },
            { text: "质量检查", link: "/development/quality" },
            { text: "仓库规范", link: "/development/repository-policy" },
            { text: "文档部署", link: "/development/deployment" },
            { text: "发布与签名", link: "/development/releasing" },
          ],
        },
      ],
      "/project/": [
        {
          text: "项目",
          items: [
            { text: "贡献指南", link: "/project/contributing" },
            { text: "安全策略", link: "/project/security" },
            { text: "行为准则", link: "/project/code-of-conduct" },
            { text: "更新日志", link: "/project/changelog" },
            { text: "许可证", link: "/project/license" },
          ],
        },
      ],
    },
    search: {
      provider: "local",
      options: {
        translations: {
          button: { buttonText: "搜索文档", buttonAriaLabel: "搜索文档" },
          modal: {
            noResultsText: "没有找到结果",
            resetButtonTitle: "清除查询",
            footer: {
              selectText: "选择",
              navigateText: "切换",
              closeText: "关闭",
            },
          },
        },
      },
    },
    outline: { level: [2, 3], label: "本页目录" },
    docFooter: { prev: "上一页", next: "下一页" },
    lastUpdated: { text: "最后更新" },
    darkModeSwitchLabel: "外观",
    lightModeSwitchTitle: "切换到浅色模式",
    darkModeSwitchTitle: "切换到深色模式",
    sidebarMenuLabel: "菜单",
    returnToTopLabel: "返回顶部",
    footer: {
      message: "基于 MIT OR Apache-2.0 许可发布",
      copyright: "Copyright © 2026 Sys2Sys contributors",
    },
  },
});
