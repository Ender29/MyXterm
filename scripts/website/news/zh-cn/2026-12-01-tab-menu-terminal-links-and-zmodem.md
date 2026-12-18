---
title: 标签页菜单、终端链接、ZMODEM 和按会话日志
slug: tab-menu-terminal-links-and-zmodem
publish: 2026-12-01
kind: announcement
summary: 带有“断开连接”的标签页菜单、显示真实地址的终端链接、ZMODEM、按会话日志、记住 SSH 密码，以及 known_hosts 的修复。
source: c2866611fc79
---

以下全部内容都在2026年12月1日合并进了主分支。新功能都是初步实现，标记为部分完成。所有这些都包含在 [12 月 1 日的预览版 f1fe4e2](https://github.com/adramelech/MyXterm/releases/tag/preview-f1fe4e2) 中。

## 新增

### 每个标签页都有的菜单

右键点击标签页，或在标签页上按 Shift+F10（[#57](https://github.com/adramelech/MyXterm/pull/57)）：

- **复制会话**、**重命名**（macOS 上是 ⌘⇧R，其他系统是 Ctrl+Shift+F2）、**编辑会话…**、**打开文件**、**向右拆分**、**复制 SSH 命令**。
- **断开连接** 会结束连接，但保留标签页及其输出。只有按 R 或点击“重新连接”按钮才会再次连接。
- **关闭其他标签页**，或关闭左侧、右侧的标签页。PROD 主机始终会点名列出。
- 拖动标签页可以调整顺序，也可以使用“标签页左移”和“标签页右移”。

### 终端链接与命令标记

OSC 8 链接（`ls --hyperlink`、`gcc`、`git`）会在打开之前显示它们的真实地址（[#53](https://github.com/adramelech/MyXterm/pull/53)）。网页链接用 ⌘-点击或 Ctrl-点击打开；ssh、mailto 和 rdp 链接会先询问；javascript 和 data 链接永远不会打开。借助 Shell 发出的 OSC 133 标记，你可以在提示符之间跳转，失败的命令会有标记，还可以使用 **复制上一条命令的输出**（[Shell 配置说明](https://github.com/adramelech/MyXterm/blob/main/docs/user/LINKS_AND_PROMPTS.md)）。

### 日志、ZMODEM 和密码

- 会话编辑器新增了 **日志** 标签页：自动记录或从不记录、文件夹、带实时预览的文件名、追加或新建文件、纯文本或原始字节、时间戳。键入的输入永远不会被记录。**编辑 > 将输出保存到文件…** 或 **将输出保存为 HTML…** 会保存回滚缓冲区（[#58](https://github.com/adramelech/MyXterm/pull/58)）。
- 在服务器、交换机或串口控制台上运行 `sz` 或 `rz`，窗格会提示通过终端本身接收或发送文件（[#60](https://github.com/adramelech/MyXterm/pull/60)）。接收的文件绝不会替换已有文件。
- 在 macOS 和 Linux 上使用默认的系统 ssh 时，询问密码的提示会显示一张带有 **记住此密码** 的卡片，默认从不勾选（[#25](https://github.com/adramelech/MyXterm/pull/25)）。与 MobaXterm 一样，保存后的会话会自动登录，但仅限已在 known_hosts 中的主机。

### X11 与网站

- X11 在你刚装好 XQuartz 后就能直接使用正在运行的 XQuartz，无需注销，并提供 **启动 XQuartz**。窗格提示不再遮挡终端（[#62](https://github.com/adramelech/MyXterm/pull/62)）。
- 网站新增了[文章](/articles/)、[文档](/docs/guides/)下的指南，以及一个包含 12 款工具的[对比](/alternatives)页面，其中有 mRemoteNG、Remmina、WindTerm 和 electerm（[#64](https://github.com/adramelech/MyXterm/pull/64)、[#68](https://github.com/adramelech/MyXterm/pull/68)）。语言菜单的名称现在包含它可见的文字，这是 Lighthouse 提出的问题（[#65](https://github.com/adramelech/MyXterm/pull/65)）。

## 修复

- **Windows：MyXterm 保存 known_hosts 时打开的连接可能失败。** 写入方现在会锁定一个单独的文件，并一步换入新的 known_hosts；无法读取的 known_hosts 会让连接停止，而不是被当作“没有已知主机”（[#67](https://github.com/adramelech/MyXterm/pull/67)）。该问题由 Windows CI 发现。
- 会话编辑器可以再次滚动，文本框在框内任意位置点击都能获得焦点，命令面板中的“编辑所选会话…”也恢复正常（[#57](https://github.com/adramelech/MyXterm/pull/57)）。
- 保存的输出中绝不会包含隐藏的命令标记（[03be1dc](https://github.com/adramelech/MyXterm/commit/03be1dc)）。

## 尚未测试

已在 macOS 屏幕上看到：终端链接、标签页菜单、从菜单中重命名和断开连接，以及关闭左侧或右侧的标签页。尚未在屏幕上看到：拖动标签页、⌘⇧R、“日志”标签页、保存输出、X11 提示栏、ZMODEM 卡片和记住密码的卡片。尚未测试：Windows 和 Linux 桌面、通过真实 Telnet 的 ZMODEM、对真实主机执行“断开连接”，以及配合 Windows 系统 ssh 记住密码（这一点没有变化，它仍会在终端里询问）。

试用过了吗？欢迎通过 [Issue](https://github.com/adramelech/MyXterm/issues) 告诉我们哪些能用。
