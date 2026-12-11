---
layout: home
title: 局域网双向远程控制

hero:
  name: Sys2Sys
  text: 局域网双向远程控制
  tagline: Windows 控制 macOS，macOS 控制 Windows。无云端、端到端加密、自动发现。
  image:
    src: /logo.png
    alt: Sys2Sys
  actions:
    - theme: brand
      text: 快速开始
      link: /guide/getting-started
    - theme: alt
      text: 架构与安全
      link: /architecture/overview
    - theme: alt
      text: GitHub
      link: https://github.com/OPBR/sys2sys

features:
  - icon: 🔐
    title: 端到端加密
    details: X25519 临时密钥协商，HKDF-SHA256 派生会话密钥，ChaCha20-Poly1305 加密每一帧。PIN 只用于认证握手。
  - icon: ↔️
    title: 真正双向
    details: 同一个应用内切换被控端与控制端。Windows 与 macOS 之间可以互相控制，主修饰键自动映射。
  - icon: 📡
    title: 局域网自动发现
    details: 通过 mDNS 广播与发现设备，输入 6 位 PIN 即可连接。也可手动输入 IP 与端口。
  - icon: 🖥️
    title: 原生性能
    details: Tauri 2 + Rust 负责采集、编码、网络与输入注入；React 界面只负责渲染与控制。
  - icon: 🧩
    title: 单控制端
    details: 同一时间只允许一台控制端，避免输入冲突；连续 5 次 PIN 错误自动更换 PIN。
  - icon: 🛡️
    title: 开源可审计
    details: 协议、加密、采集与注入全部开源。没有遥测、没有云端中转，可自行审计与构建。
---

::: warning 仅用于你拥有或获得明确授权的设备
Sys2Sys 是远程控制软件。请只在你拥有、或已获得设备所有者明确授权的情况下使用。不要用它进行隐蔽监控、未授权访问或任何违法活动。
:::

## 项目状态

当前版本为 **0.1.0 alpha**，已经可以在同一局域网内完成屏幕共享与键鼠控制。视频仍使用 JPEG over TCP，尚未接入 WebRTC；剪贴板同步、音频与文件传输在路线图中。生产环境使用前请阅读[安全模型](/architecture/security)。

## 下载

从 [GitHub Releases](https://github.com/OPBR/sys2sys/releases) 获取预构建包：

- **macOS（Universal）**：`.dmg`，支持 Apple Silicon 与 Intel
- **Windows（x64）**：`.exe` 安装包
- 每个版本附带 `SHA256SUMS.txt`，安装前请校验

当前发布为**未签名 alpha** 构建。macOS 可能需要在 Finder 中右键应用选择“打开”；Windows SmartScreen 选择“更多信息 → 仍要运行”。

## 它是如何工作的

<div class="architecture-figure">
  <img src="/architecture.svg" alt="Sys2Sys 架构图：控制端与被控端通过局域网 mDNS 发现、TCP 加密通道交换画面与输入事件" />
</div>

控制端启动后通过 mDNS 发现被控端，使用 PIN 完成 X25519 握手并派生会话密钥；被控端采集屏幕、编码为 JPEG，加密后发送；控制端把键鼠事件加密发回，由被控端注入本机桌面。所有流量仅在两台设备之间传输。

## 从这里开始

- [快速开始](/guide/getting-started)：安装、权限与第一次连接
- [使用说明](/guide/usage)：被控端、控制端、快捷键与画质
- [架构总览](/architecture/overview)：线程模型、数据流与设计取舍
- [传输协议](/architecture/protocol)：握手、分帧与消息格式
- [仓库规范](/development/repository-policy)：哪些内容可以提交，哪些绝对不能
