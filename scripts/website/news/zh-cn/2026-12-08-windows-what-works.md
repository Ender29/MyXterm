---
title: "适用于 Windows 的免费 SSH 客户端：MyXterm 0.1.0"
slug: windows-what-works
publish: 2026-12-08
kind: announcement
summary: MyXterm 0.1.0 是适用于 Windows 10 和 11 的免费 SSH 客户端，带有 SFTP：提供 MSI、zip 或 Scoop 安装，支持 PowerShell 和 WSL 标签页、RDP，并说明哪些内容尚未测试。
image: assets/os/windows-hosts-dark.png
image_alt: Windows 11 上的“主机”页面，已保存的会话带有 PROD、STG 和 LAB 标签，深色主题。
image_caption: Windows 11，2026 年 12 月 6 日。演示主机使用文档专用地址。
source: c871430e8463
---

MyXterm 0.1.0 是一款免费开源的 SSH 客户端，带有 SFTP 浏览器，适用于 x64 电脑上的 Windows 10 和 11。这篇文章是简短版本：哪些功能可用、如何安装，以及哪些内容我们还没有测试。从 WSL 标签页到 COM 串口的全部细节，都在新的指南 [Windows 上的 MyXterm](/articles/myxterm-on-windows) 中。

## 安装

- **安装程序：** `.msi` 会为所有用户安装到 `C:\Program Files\MyXterm`，并支持原地升级。静默安装命令：`msiexec /i <file>.msi /qn`。
- **便携版：** `.zip` 不需要安装程序，也不需要管理员权限。会话、设置和受信任的主机都保存在 `myxterm.exe` 旁边的 `data` 文件夹中，所以它也可以从 U 盘运行。
- **Scoop：** `scoop bucket add myxterm https://github.com/adramelech/scoop-bucket`，然后执行 `scoop install myxterm/myxterm`。
- **Microsoft Store：** 已于 12 月 4 日提交，目前仍在认证中。

Windows 版本的文件尚未经过代码签名，所以 SmartScreen 会显示“Windows 已保护你的电脑”（Windows protected your PC）。请先对照 `SHA256SUMS` 校验文件，再选择“更多信息”（**More info**）和“仍要运行”（**Run anyway**）。所有文件都在[下载页面](/download-windows)上。

## 可用的功能

- **本地标签页：** 默认使用 PowerShell 7 或 Windows PowerShell；Shell 选择器中有 cmd、Git Bash、MSYS2、Cygwin 以及每一个 WSL 发行版。
- **SSH：** 默认使用内置引擎，因为 Windows 自带的 OpenSSH 客户端无法在多个窗格之间共用一条连接；也可以按会话选择系统 OpenSSH。首次连接时会检查主机密钥，并保存在与 OpenSSH 相同的 `known_hosts` 文件中。
- **“文件”面板和 Commander：** 在同一条连接上，终端旁边就是 SFTP，还有在电脑与服务器之间进行双面板复制的功能。
- **远程桌面**可以在标签页中使用（仍属实验性功能），如果你愿意，也可以用“远程桌面连接”（Remote Desktop Connection）。VNC 会在你的 VNC 查看器中打开；内置的 VNC 标签页在[路线图](/roadmap)上。还有 COM 串口上的串口控制台。
- **密码**保存在 Windows 凭据管理器中，绝不写入文件。
- **快捷键**使用 Ctrl+Shift，与 Windows Terminal 一致。终端中可以输入 @ 和 { 这类 AltGr 字符。

自 0.1.0-rc.1 以来的每个版本，在发布之前都在 Windows 11 和 Windows Server 2022 上手动测试过，包括 SSH、SFTP 和远程桌面。对于候选版本 5，测试涵盖了安装程序、PowerShell 和 cmd 标签页、拆分窗格、使用密钥的 SSH、SFTP、端口转发和 SOCKS 代理。以下截图来自 12 月 6 日的 Windows 11，SSH 连接的是同一台电脑：

![同一标签页中的两个 PowerShell 窗格，每个都标有 LOCAL](/assets/os/windows-terminal-split-dark.png)
![新的主机密钥卡片，显示 SHA256 指纹以及“信任并保存”“仅信任一次”和“取消”按钮](/assets/os/windows-hostkey-dark.png)
![SSH 终端，旁边是“文件”面板（SFTP）](/assets/os/windows-files-dark.png)
![Commander：这台电脑和服务器并排显示，附带已校验的复制](/assets/os/windows-commander-dark.png)
![关闭 PROD 标签页前会先询问](/assets/os/windows-prod-strip-dark.png)

## 已知限制

- 尚无代码签名，也没有 ARM64 版本。
- 在 Windows 上尚未手动测试的内容：使用真实适配器的串口、X11 转发、125% 和 150% 的显示缩放，以及在应用内部更新。
- 带 Shift 和标点键的快捷键遵循美式键盘布局：在德语布局下，Ctrl+Shift+, 不会打开“设置”。

## 告诉我们

发现了问题，或者某些功能在你的电脑上表现不同？请发起 [GitHub Discussion](https://github.com/adramelech/MyXterm/discussions)，或者提交 [issue](https://github.com/adramelech/MyXterm/issues)。大多数修复会在几小时到几天内发布。
