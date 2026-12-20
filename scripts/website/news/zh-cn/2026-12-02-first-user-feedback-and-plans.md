---
title: 首批用户已经开始试用 MyXterm，这是他们提出的需求
slug: first-user-feedback-and-plans
publish: 2026-12-02
kind: announcement
summary: 默认使用内置 RDP、选中即复制和 Mac 图标问题已修复；密码更改和自定义标签正在开发中。另有 RC 测试发现的问题和后续计划。
source: 2c99e403bcc2
---

项目之外的人已经开始使用预览版，并通过 [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions) 给我们留言。12月1日和2日共收到六个讨论串，谢谢大家。以下是12月3日的最新状态。

## 测试者提出的需求

| 需求 | 状态 |
|---|---|
| 在 Mac 上不依赖微软应用打开 RDP 会话（[#89](https://github.com/adramelech/MyXterm/discussions/89)） | 已在 [#93](https://github.com/adramelech/MyXterm/pull/93) 中**修复** |
| 像 PuTTY 一样选中即复制（[#90](https://github.com/adramelech/MyXterm/discussions/90)） | 已在 [#95](https://github.com/adramelech/MyXterm/pull/95) 中**修复** |
| 最新 macOS 上 Dock 图标显示为空白（[#88](https://github.com/adramelech/MyXterm/discussions/88)） | 已在 [#96](https://github.com/adramelech/MyXterm/pull/96) 中**修复** |
| 更改或忘记已保存的密码（[#87](https://github.com/adramelech/MyXterm/discussions/87)） | 开发中 |
| 在 PROD 之外使用你自己的环境标签（[#86](https://github.com/adramelech/MyXterm/discussions/86)） | 开发中 |
| Git 插件（[#66](https://github.com/adramelech/MyXterm/discussions/66)） | 随插件系统一起提供，时间靠后 |

只有拉取请求合并之后，我们才会写“已修复”。

**RDP。** 有测试者被要求安装 Windows App，可 MyXterm 本来就有自己的 RDP 标签页。现在 RDP 会话默认在这个标签页中打开。在“设置 > 远程桌面 > RDP 客户端”中可以在“内置”和“系统应用”之间切换，每个会话还有各自的“打开方式”选项。目前仍有两点限制：经过 SSH 隧道的会话仍需使用系统应用，VNC 仍在系统查看器中打开。

**选中即复制**是一个设置项，默认关闭，还可以选择用鼠标按键粘贴；向 PROD 粘贴时仍会先询问。**Mac 图标**现在采用较新版本 macOS 所期望的格式；我们自己的 macOS 26 上没有出现过空白图标，所以需要反馈者来确认修复是否有效。这三项修复都会进入下一个预览版。

**开发中。** “更改密码”和“忘记密码”将加入会话编辑器和“凭据”窗口。自定义标签（DEV、QA、客户名称）可以设置颜色，以及一个可选的“类生产环境”标记。在插件推出之前，`git`、`lazygit` 和 `tig` 可以在任意标签页中使用。

## 候选版本测试发现了什么

首个候选版本的构建经过了独立的手动测试，覆盖 macOS、Windows 和 Linux。测试发现了真实的问题，RC1 不会带着这些问题发布：

- 在 macOS 上，保存凭据可能导致应用卡死。已在 [#99](https://github.com/adramelech/MyXterm/pull/99) 中**修复**。
- “记住密码”并不总是有效。开发中。
- 有一条粘贴路径可以绕过 PROD 会话的粘贴保护。开发中。
- Linux 便携版安装包启动即崩溃。已在 [#107](https://github.com/adramelech/MyXterm/pull/107) 中**修复**。
- RDP 标签页在调整大小后并不总是重绘。开发中。
- PROD 对话框无法完全用键盘操作。已在 [#104](https://github.com/adramelech/MyXterm/pull/104) 中**修复**。

## 已签名的 Mac 下载：开发中

MyXterm 现在有了 Apple Developer 账号和 Developer ID 证书。CI 中的签名和公证已经合并（[#98](https://github.com/adramelech/MyXterm/pull/98)），但还没有检查过已签名的构建。从下一个构建开始，Mac 下载包将使用 Developer ID 签名并经 Apple 公证，因此打开时不会再出现“已损坏”或“身份不明的开发者”警告。我们不会上架 Mac App Store：它的沙盒会限制 Shell、ssh-agent、串口和 `~/.ssh`。我们计划改用 Homebrew。

## 接下来做什么，何时做

以下全部属于**计划**。日期只是大致估计，也可能调整。

| 时间（大致） | 内容 |
|---|---|
| 2026年12月 | **RC1**，在上述剩余修复完成之后。 |
| 2026年12月或2027年1月 | **RC2**，用于测试应用内已签名的更新通知。项目所有者的更新签名密钥现已内置（[#94](https://github.com/adramelech/MyXterm/pull/94)），因此 RC1 能够得知 RC2 的存在。 |
| 2027年 Q1 | Microsoft Store；macOS 的 Homebrew。 |
| 2027年 | 插件系统（Git 随之而来）、密码库界面、内置 VNC。 |

[路线图](/roadmap)中有同样的计划。

## 告诉我们还缺什么

试用过预览版了吗？请在 [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions) 告诉我们哪里出了问题，或者还缺什么。截图中请遮盖主机名和地址。
