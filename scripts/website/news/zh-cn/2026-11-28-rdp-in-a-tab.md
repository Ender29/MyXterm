---
title: 标签页中的 RDP：首个实验性构建
slug: rdp-in-a-tab
publish: 2026-11-28
kind: announcement
summary: MyXterm 现在可以在独立的标签页中显示 Windows 桌面，与 SSH 会话并排放置。该功能为实验性质，默认关闭：本文说明它如何工作，以及还缺少什么。
source: e29a2f39fafd
---

到目前为止，RDP 会话会打开系统自带的客户端（macOS 上是 Windows App，Windows 上是 `mstsc`，Linux 上是 FreeRDP 或 Remmina），这一点仍是默认行为。现在新增了第二种方式：远程桌面直接在 **MyXterm 标签页内**打开，并带有与每个 SSH 窗格相同的身份栏和键盘规则。

该功能处于实验阶段。请在 **设置 > 远程桌面 > “在标签页中打开 RDP 会话”**（Open RDP sessions in a tab）中开启，也可以在会话编辑器里按会话设置：**“打开方式：MyXterm 标签页”**。

## 工作方式

RDP 协议由 [IronRDP](https://github.com/Devolutions/IronRDP) 处理，这是一个开源的 Rust 实现，它运行在**每个标签页各自独立的辅助进程**中（[9c6d93e](https://github.com/adramelech/MyXterm/commit/9c6d93e)、[13243c1](https://github.com/adramelech/MyXterm/commit/13243c1)）。如果某台服务器让辅助进程崩溃，受影响的只有那一个标签页，其他内容不受牵连。应用把辅助进程报告的一切都视为不可信，MyXterm 退出时辅助进程也会随之退出。

只有桌面中发生变化的部分才会重绘，标签页隐藏时则完全不绘制；在服务器允许的情况下，远程桌面会跟随窗口大小变化。点击桌面区域即可把键盘交给它；按 ⌘;（macOS）或 Ctrl+Shift+Space 可以把键盘收回。**Ctrl+Alt+Del** 和 **断开连接** 就在身份栏里。

## 先验证证书，再处理密码

这是我们最看重的部分。

- MyXterm 自己检查服务器证书，使用的验证器与 FTPS 客户端相同。首次连接时，你会看到证书、它的 SHA-256 指纹，以及它不被信任的原因，而此时**还没有发送任何数据**。你可以针对该主机和端口信任这张证书，它随即被固定下来。如果证书之后发生变化，连接会直接中止，即使新证书由受信任的机构签发也一样。
- **只有在证书被接受之后才会读取密码**，每次连接只读取一次，并且只在网络级别身份验证（NLA）内部使用。
- 默认要求 NLA。会话可以明确允许不带 NLA 的 TLS，此时**完全不会发送密码**，你需要改为在 Windows 登录界面输入。旧的“标准 RDP 安全性”模式从不提供。
- **“在钥匙串中记住此密码”**（Remember this password in the keychain）默认关闭。勾选后，密码只会在 NLA 登录成功之后保存，并且是仅用于该主机的具名凭据。如果服务器之后拒绝了已保存的密码，MyXterm 会再次询问你，绝不会自行重试，因此一个过期的密码不会锁定账户。
- 生产会话需要在“连接”上再按一次确认。

在功能合并之前，我们完成了两轮安全修复（[a958f58](https://github.com/adramelech/MyXterm/commit/a958f58)、[7794d4e](https://github.com/adramelech/MyXterm/commit/7794d4e)）：加密开始之前以明文发送的字节会被拒绝，密码只能到达发出请求的那个连接。

## 测试情况

- 每次变更都在 CI 中测试：对 Linux 上真实的 **xrdp** 服务器，以及试图降低安全级别的伪造服务器。
- 2026年11月28日手动测试：从 macOS 通过 NLA 连接到一台 **Windows Server 2022**。证书卡片、桌面、鼠标、键盘、调整大小、Ctrl+Alt+Del 和断开连接都正常。同时发现两个键盘问题，正在修复：不经物理按键输入的文本（听写、部分自动输入工具）会变成错误的字母，快速连按时会丢失其中一个按键。
- 尚未测试：Windows 和 Linux 桌面上的标签页，以及繁忙桌面下每帧的开销。

## 尚未支持

剪贴板、驱动器和打印机共享、音频、多显示器、RD Gateway、自动重新连接，以及标签页内通过 SSH 隧道的 RDP（目前经过隧道的会话会在系统客户端中打开）。`.deb`、`.rpm`、AppImage 和 `.msi` 安装包接下来会带上辅助进程；在此之前，它们仍使用系统客户端。

试用过了吗？欢迎通过 [Issue](https://github.com/adramelech/MyXterm/issues) 告诉我们哪些能用。
