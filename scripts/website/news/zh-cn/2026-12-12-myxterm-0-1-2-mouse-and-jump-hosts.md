---
title: MyXterm 0.1.2：mc 和 vim 中的鼠标，保留跳板机
slug: myxterm-0-1-2-mouse-and-jump-hosts
publish: 2026-12-12
kind: announcement
summary: MyXterm 0.1.2 让鼠标可以在 mc、htop、vim 和 tmux 中使用，保留 ~/.ssh/config 中的跳板机，并修复了用户在 0.1.0 之后报告的问题。
source: 665698d1261f
---

[MyXterm v0.1.2](https://github.com/adramelech/MyXterm/releases/tag/v0.1.2) 已发布在 GitHub 上。它修复了用户在 [0.1.1](/news/myxterm-0-1-1-terminal-scrollbar) 之后报告的问题。感谢每一位来信的用户，也感谢那位为 [#196](https://github.com/adramelech/MyXterm/issues/196) 提交了修复和测试的用户。

## 新增

- **终端程序中的鼠标。** 当 Midnight Commander、htop、启用了 `mouse=a` 的 vim 和 tmux 请求使用鼠标时，它们现在可以收到点击、拖动和滚轮操作（[#220](https://github.com/adramelech/MyXterm/issues/220)）。像以前一样，按住 **Shift** 可以选择文本或向回滚动。已在 Windows 11、Linux 和 macOS 上手动检查过。
- **窗口会记住大小和位置**，如果上次是最大化或全屏，下次也会以同样的状态恢复（[#212](https://github.com/adramelech/MyXterm/issues/212)）。
- **MobaXterm 导入中支持 RDP 和 VNC 会话**，包括主机、端口、用户名（RDP）、文件夹和备注。位于 SSH 网关或 RD 网关之后的会话会被跳过，并说明原因。密码仍然绝不会被导入。

## 已修复

- 当 `~/.ssh/config` 中的主机通过 `ProxyCommand`、`Host *.lab` 这样的通配符块或 `Match` 块来设置跳板机时，MyXterm 会绕过它的跳板机（[#205](https://github.com/adramelech/MyXterm/issues/205)）。现在每台主机都按 `ssh` 解析的方式来解析。如果 MyXterm 无法确定某台主机的路由，就不会导入它，并会用通知指出这台主机。
- 当 shell 不通过 OSC 7 报告所在文件夹时（比如原版 bash），“文件”面板不会跟随终端所在的文件夹（[#207](https://github.com/adramelech/MyXterm/issues/207)）。在 Linux 服务器上，现在当你按 Enter 时，它会通过自己的通道向服务器查询；不会向你的终端输入任何内容。
- 带有已保存凭据的 MobaXterm 会话被导入时，用户名是 `[admin]`；现在是 `admin`。
- 登录被拒绝时，现在会列出服务器提供的认证方式（[#208](https://github.com/adramelech/MyXterm/issues/208)）；那里报告的失败问题仍在调查中。
- 当“设置”和其他工具页面比窗口高时，现在可以滚动（[#175](https://github.com/adramelech/MyXterm/issues/175)、[#203](https://github.com/adramelech/MyXterm/issues/203)）。
- 在小屏幕或缩放后的屏幕上，首个窗口的标题栏会跑到屏幕上方（[#221](https://github.com/adramelech/MyXterm/issues/221)）。现在窗口会适应屏幕。
- “隧道”页面上的部分文字在“深色”和“高对比度”主题中是黑色的（[#219](https://github.com/adramelech/MyXterm/issues/219)）。
- 使用系统 OpenSSH 的 SSH 标签页可能会以“too long for Unix domain socket”退出（[#196](https://github.com/adramelech/MyXterm/issues/196)）。
- 通过 RDP 连接启用了远程桌面授权的 Windows Server 时，会失败并提示“invalid securityHeaderFlags”（[#199](https://github.com/adramelech/MyXterm/pull/199)）。已针对这样的服务器手动检查过。
- Microsoft Store 软件包现在遵循 Store 的虚拟化策略（[#209](https://github.com/adramelech/MyXterm/pull/209)），因此需要 Windows 11。在 Windows 10 上，请使用 .msi、zip 或 winget 软件包。
- 在 Windows COM 串口上输入时，如果端口正在等待数据，输入会卡住（[#217](https://github.com/adramelech/MyXterm/issues/217)）。
- 用 X 按钮关闭窗口时，现在会像“退出”一样完成会话日志的写入。

[发行说明](/docs/changelog#v0.1.2)中列出了每一个条目，其中包括对 P-521 签名代码的一次安全更新。

## 尚未测试

- Windows 上的串口、套接字修复和小屏幕适配：仅有自动化测试。
- 在 mc、htop、vim 和 tmux 中按住 Shift 拖动来选择：仅有自动化测试。
- 窗口的大小和位置：已在 macOS 上手动检查，并在 Linux 上检查了最大化；Windows 上没有检查。
- 两项导入功能：已用测试文件手动检查，没有通过真实的跳板机检查。
- 跟随终端所在文件夹：在 Check Point 上尚未测试。
- “隧道”页面的颜色：在 Linux 上没有完整检查。
- Store 软件包：尚未从 Store 安装过。

## 更新

请从[下载页面](/download)获取 0.1.2。请对照 `SHA256SUMS` 校验每个下载文件（[方法](/articles/is-myxterm-safe-to-install)）。

还有问题或缺少什么功能？请在 [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions) 发起讨论，或者[提交 issue](https://github.com/adramelech/MyXterm/issues)。我们通常会在几小时内回复，最迟几天。
