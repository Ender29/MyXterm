---
title: RDP 标签页中的复制粘贴，以及适配更多系统的 Linux 安装包
slug: rdp-clipboard-and-linux-packages
publish: 2026-11-29
kind: announcement
summary: 文本和文件现在可以在你的电脑与 RDP 标签页之间双向传递。此外还修复了 Linux 安装包和高对比度主题的问题。
source: 8ee8256d808e
---

这些改动正在评审和测试中，评审通过后才会进入下一个预览版。先说新增内容，再说修复内容。

## 新增

### 在 RDP 标签页中复制和粘贴文本

文本现在可以在你的电脑与远程会话之间双向传递（[501154b](https://github.com/adramelech/MyXterm/commit/501154b)）。

- 在你的 Mac 或 PC 上复制，点击进入远程桌面后粘贴。在 macOS 上，**⌘C、⌘X 和 ⌘V** 在远程会话中同样可用，它们会作为 Ctrl+C/X/V 发送，与 Microsoft 自己的 Mac 客户端一致。
- 在远程会话中复制，然后在你的电脑上粘贴。
- 只有在该标签页拥有你的键盘、且远程端提出请求时，你的文本才会发送过去；最多 1 MB，绝不截断。
- 自行执行复制操作的远程端无法替换你的剪贴板：文本只会在你刚使用过该标签页之后才传给它。否则，标签页的身份栏中会出现 **复制远程文本**。
- 在生产（PROD）主机上，只有你执行粘贴时文本才会发送，并且粘贴多行内容需要再按一次确认。

已在 Windows Server 2022 上手动验证。

### 在 RDP 标签页与电脑之间复制文件

文件同样可以双向传递（[e3b3dd9](https://github.com/adramelech/MyXterm/commit/e3b3dd9)、[caf639c](https://github.com/adramelech/MyXterm/commit/caf639c)）。

- **从你的电脑到远程：** 在 Finder 或资源管理器中复制文件，然后在远程文件夹中按 ⌘V 或 Ctrl+V。你也可以把文件拖放到远程桌面上，或使用 **发送文件…**。离开该标签页时，文件会从远程剪贴板中取走。
- **从远程到你的电脑：** 在远程端复制文件，较小的内容（最多 256 MB 和 200 个文件）会进入你的剪贴板，可直接在 Finder 或资源管理器中粘贴。更大的内容则要等你点击 **复制到剪贴板** 或 **保存远程文件…**。
- 绝不会覆盖任何文件：已存在的文件会获得新名称，例如“report (1).pdf”。危险的文件名会被跳过并列出。保存下来的文件会被标记为已下载，就像浏览器那样。
- 不适用于 PROD 主机。文件夹暂不支持复制。

已在 Windows Server 2022 上验证：双向各传两个文件，逐字节一致。

### 通过 Linux 安装包使用标签页中的 RDP

`.deb`、`.rpm` 和 AppImage 现在包含 RDP 辅助进程，因此安装后即可使用标签页中的 RDP（[65b0e65](https://github.com/adramelech/MyXterm/commit/65b0e65)）。在没有自带 RDP 客户端的电脑上（没有 Remmina 或 FreeRDP），RDP 会话现在会在 MyXterm 标签页中打开，而不是显示错误（[1a71b27](https://github.com/adramelech/MyXterm/commit/1a71b27)）。

## 修复

- **较旧系统上的 Linux 安装包。** `.rpm` 无法在 Rocky Linux 9 上安装，因为程序所需的 C 库比 RHEL 9、Debian 12 或 Ubuntu 22.04 自带的更新。现在它面向这些系统及更新的系统构建，并且构建过程会检查这一点（[388e297](https://github.com/adramelech/MyXterm/commit/388e297)）。已在 Rocky Linux 9.9 上验证：可以安装并启动。
- **全新 Ubuntu 桌面上的 Linux 便携包。** `.tar.gz` 无法启动，因为普通的 Ubuntu 安装中缺少两个小型键盘库。现在压缩包和 AppImage 都自带了它们（[e2d7a8a](https://github.com/adramelech/MyXterm/commit/e2d7a8a)）。
- **高对比度主题中的白色文本。** 纯白色的终端文本被画成了黑底黑字，导致命令和大部分输出消失。这个问题在 Linux 上发现，但影响所有系统（[c1e37f6](https://github.com/adramelech/MyXterm/commit/c1e37f6)）。
- **测试中发现的两处剪贴板修复：** 一条过时的“文件在远程剪贴板上”提示，以及“保存”会中断仍在进行的复制到剪贴板操作（[0ee3695](https://github.com/adramelech/MyXterm/commit/0ee3695)、[caf639c](https://github.com/adramelech/MyXterm/commit/caf639c)）。

## 尚未测试

从 Windows 会话复制文件并粘贴到 Finder、与 xrdp 和 GNOME 服务器之间的复制粘贴、保存到 FAT 或 exFAT 格式的 U 盘，以及超大内容的复制。

试用过了吗？欢迎通过 [Issue](https://github.com/adramelech/MyXterm/issues) 告诉我们哪些能用。
