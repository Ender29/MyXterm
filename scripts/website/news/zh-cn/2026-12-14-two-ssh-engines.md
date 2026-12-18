---
title: 两种 SSH 引擎和主机密钥卡片
slug: two-ssh-engines
publish: 2026-12-14
summary: MyXterm 可以使用你系统中的 OpenSSH，也可以使用自带的内置引擎。本文介绍如何选择、内置引擎会检查什么，以及窗格内如何登录。
image: assets/crops/editor-detail.png
image_alt: 会话编辑器，已选择 PROD，显示 SSH 字段和命令预览。
image_full: assets/shots1120/editor-dark.png
image_caption: 会话编辑器。虚构的演示数据。
source: 68fc2108ac34
---

MyXterm 有两种建立 SSH 连接的方式，你可以为每个会话选择其中一种。两种方式都在 2026年11月27日加入。

## 系统 OpenSSH

在 macOS 和 Linux 上，SSH 标签页默认运行你自己的 `ssh`。你的 `~/.ssh/config`、代理和 known_hosts 的工作方式，与在其他任何终端里完全一样。MyXterm 启动它时会带上控制套接字，因此拆分窗格、复制的标签页和“文件”面板共用同一个连接，你只需登录一次。

## 内置引擎

第二种引擎是 MyXterm 自己的，基于 Rust 库 russh 构建（[0201703](https://github.com/adramelech/MyXterm/commit/0201703)）。选择它的原因见 [ADR-0004](https://github.com/adramelech/MyXterm/blob/main/docs/architecture/adr/ADR-0004-native-ssh-russh.md)。你可以在会话编辑器的“高级 SSH”下勾选“内置 SSH 引擎”来启用它（[c206ae0](https://github.com/adramelech/MyXterm/commit/c206ae0)）。在 Windows 上它是默认引擎，因为随系统附带的 OpenSSH 无法让多个窗格共用一个连接。

它能做到：

- **在跳板链的每一跳上检查 known_hosts**：支持明文和哈希条目、`[host]:port`、通配符以及 `@revoked`。主机密钥变更、被吊销或无法读取时会直接中止连接。界面会显示新旧两个指纹，唯一的按钮是“断开连接”，并且不会向该服务器发送任何内容。
- **认证代理**：依次尝试 ssh-agent、密钥文件、密码，最后是 keyboard-interactive，并且只使用服务器提供的方法。每一跳的每个提示只会询问一次，输错的密码绝不会自动再次发送。
- **跳板机**（ProxyJump 链）、支持调整大小的 PTY shell、exec、SFTP 以及本地转发。

目前尚不支持的选项（X11、代理转发和远程命令）会在编辑器中被拒绝，而不是被悄悄忽略。

## 在窗格内登录

使用内置引擎时，每个问题都会以卡片形式出现在提出它的窗格内，绝不会弹出单独的窗口（[fef3cb5](https://github.com/adramelech/MyXterm/commit/fef3cb5)，[c767083](https://github.com/adramelech/MyXterm/commit/c767083)）。窗格会显示进度：正在连接、正在验证主机密钥、正在登录、正在打开 shell。

主机密钥卡片会显示指纹及其所属的那一跳，并提供“信任并保存”、“仅信任一次”和“取消”。在生产会话中，它没有 Enter 默认项。密码和密码短语卡片使用带掩码的输入框，用完后会被清除。keyboard-interactive 的文字会标注为“来自服务器，未经验证”。

后台标签页中的卡片会留在那里等待，并在标签页上显示徽标。它绝不会从你正在输入的标签页抢走焦点。在 shell 打开之前输入到终端的任何内容都会被丢弃，不会稍后再发送。

## 测试

引擎随附 22 个单元测试、17 个针对进程内 SSH 服务器的测试，以及 9 个针对 Docker 测试服务器的测试。其中包括由 OpenSSH 双向读写的 known_hosts 文件。针对公共服务器的测试结果会在之后单独发文说明。

截至 2026年11月28日，内置引擎在 [features.toml](https://github.com/adramelech/MyXterm/blob/main/docs/features.toml) 中标记为部分完成（SSH-001、SSH-013）。自动重新连接和基于证书的主机密钥尚未实现。
