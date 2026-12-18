---
title: RDP 和 VNC：默认使用内置 RDP 标签页，也可以选择系统客户端
slug: rdp-and-vnc
publish: 2027-03-15
summary: RDP 会话默认在 MyXterm 内置标签页中打开，支持剪贴板和证书固定。VNC 以及你选择的 RDP 则在系统客户端中打开。
source: 48e5c561b919
---

管理服务器的人很少只管理 Linux。MyXterm 把 RDP 和 VNC 会话与 SSH 会话保存在一起。自 2026年12月2日起，RDP 会话默认在 **MyXterm 标签页内**打开，所以 Mac 上无需安装任何 Microsoft 应用（[#93](https://github.com/adramelech/MyXterm/pull/93)）。系统自带的客户端只需改一个设置即可使用。本文描述的是 2026年12月3日 RC1 时的状态，以及此后的修复。

## 默认方式：标签页内的 RDP

标签页中显示远程桌面，身份栏和键盘规则与 SSH 窗格相同（见[首篇文章](/news/rdp-in-a-tab)）。

- 协议由 [IronRDP](https://github.com/Devolutions/IronRDP) 处理，每个标签页对应一个独立的辅助进程，因此行为异常的服务器只会影响一个标签页。
- MyXterm 自己检查服务器证书。首次连接时，在发送任何数据之前，你会看到证书及其 SHA-256 指纹；之后证书会被固定，证书发生变化时会直接中止连接。
- Windows 使用网络级别身份验证（NLA）登录。没有 NLA 的服务器（例如 xrdp）同样可用：第一次连接时，会有一张卡片询问是否仅通过 TLS 发送密码。旧的标准 RDP 安全性绝不会被提供（[#28](https://github.com/adramelech/MyXterm/pull/28)）。
- 较新的 Windows 和 GNOME 服务器所使用的图形管线已受支持，并可回退到旧版位图图形。H.264 尚未构建。
- 文本和文件可通过剪贴板双向传输（[#74](https://github.com/adramelech/MyXterm/pull/74)）；自 RC1 起，大文件会显示进度，失败时会说明原因（[#103](https://github.com/adramelech/MyXterm/pull/103)）。
- 连接同一台主机不同端口的两个会话会使用各自独立的标签页（[#100](https://github.com/adramelech/MyXterm/pull/100)）。RC1 之后，调整大小后桌面也会重绘（[#97](https://github.com/adramelech/MyXterm/pull/97)），带空格的用户名也可以使用了（[#117](https://github.com/adramelech/MyXterm/pull/117)）。

已在 macOS 上手动对 Windows Server 2022 做过测试，并在 CI 中对 xrdp 做过测试，包括调整大小。尚未支持：驱动器和打印机共享、音频、多显示器、RD 网关以及自动重连。

## 选择系统客户端时

**设置 → 远程桌面 → RDP 客户端**可以在“内置”和“系统应用”之间切换，每个会话还有自己的**打开方式**。经过 SSH 隧道的会话总是使用系统客户端，因为标签页目前还不能使用隧道。VNC 总是在系统查看器中打开，目前还没有内置的 VNC。

| | RDP | VNC |
|---|---|---|
| macOS | 通过临时 `.rdp` 文件使用 Windows App；如果没有安装任何 Microsoft 应用，则使用 Homebrew 的 FreeRDP | “屏幕共享”（`vnc://`） |
| Windows | `mstsc.exe` | TigerVNC、RealVNC、TightVNC 或 UltraVNC |
| Linux | Remmina 或 FreeRDP | `vncviewer` 或 Remmina |

如果选择了系统应用，但一个都没有安装，直连的 RDP 会话会改为在标签页中打开，并附带一条说明。

**绝不会把任何密码写入文件或传给客户端。**`.rdp` 文件只包含地址、用户名和屏幕模式。它存放在私有文件夹中（0700，文件为 0600），启动后即被删除（[86c81bb](https://github.com/adramelech/MyXterm/commit/86c81bb)）。生产环境的会话需要再确认一次才会打开。Windows 和 Linux 上的启动流程目前只有针对所生成参数的单元测试，尚未在真实机器上验证。

欢迎在 [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions) 告诉我们它与你的服务器配合得如何。
