---
title: SSH 代理、在多台主机上运行同一条命令，以及面向网络设备的 SCP
slug: ssh-proxies-run-on-many-hosts-and-scp
publish: 2026-11-29
kind: announcement
summary: 通过 SOCKS5、HTTP 和代理命令连接 SSH，先在金丝雀主机上试跑再在多台主机上运行同一条命令，以及面向没有 SFTP 的设备的 SCP。均为初次预览。
source: c0b711fb87a6
---

除非另有标注，下面所有内容都已合并到主分支，并将进入下一个预览版。新功能都是初步实现，标记为部分完成。

## 新增

### 通过代理使用 SSH

已保存的 SSH 会话可以经由 SOCKS5 代理、HTTP CONNECT 代理或代理命令连接，例如云端会话管理器（`aws ssm start-session --target %h`）。请在会话编辑器的 **网络 > 代理** 中设置（[#38](https://github.com/adramelech/MyXterm/pull/38)）。

- 它也可以用在跳板机之前。
- 代理命令是一组参数列表，而不是一行 Shell 命令。
- 代理密码只会来自一个具名的密码凭据，且该凭据的主机列表必须包含这台代理，并且需要内置 SSH 引擎。
- 代理设置无效的会话不会打开，也绝不会回退为直接连接。
- 使用系统 OpenSSH 引擎时，目前在 Windows 上不接受代理命令。

### 在多台主机上运行同一条命令

**工具 > 在多台主机上运行命令…** 会使用你在侧边栏中选中的主机（[#40](https://github.com/adramelech/MyXterm/pull/40)）。

- **预览** 会列出每台主机的环境、地址、跳板链，以及它将如何登录。
- 先在一台金丝雀主机上运行；你查看它的结果后，再点击“继续”。
- PROD 主机以及没有设置环境的主机，各自都需要勾选确认，并各自拥有自己的金丝雀主机。
- 在发送任何内容之前，会先写入一条审计记录。
- 结果会按相同的输出分组，并可导出为 TSV 或 JSON。

仅限内置引擎；暂不支持多行命令。

### 设备没有 SFTP 时使用 SCP

路由器、交换机和各类设备常常拒绝 SFTP。现在“文件”面板会切换到 **SCP 模式**：输入路径，然后点击 **下载** 或 **上传文件…**，全程使用终端自己的连接（[#41](https://github.com/adramelech/MyXterm/pull/41)）。

- 开启校验和后，两个方向都会用 SHA-256 进行校验。
- 替换已有文件前会先询问：SCP 无法写入临时文件名。
- 仅支持单个文件，暂不支持文件夹。

### 其他小改进

- tmux、vim 和 neovim 可以复制到你的剪贴板（OSC 52），但只限于你刚在该窗格中输入之后，且最多 1 MB。⌘-点击（Windows 和 Linux 上是 Ctrl-点击）可以打开网址（[#34](https://github.com/adramelech/MyXterm/pull/34)）。
- 内置 SSH 引擎优先提供后量子 ML-KEM 密钥交换（[#37](https://github.com/adramelech/MyXterm/pull/37)）。
- 网站新增了[路线图](/roadmap)页面（[#42](https://github.com/adramelech/MyXterm/pull/42)）。

## 修复

- 连接框现在可以接受 `rdp://` 和 `vnc://` 地址；关闭带有活动 RDP 的标签页时，会显示会话名称，而不是“0 个活动会话”（[#32](https://github.com/adramelech/MyXterm/pull/32)）。
- 高对比度主题中白色文本不可见的修复已合并（[#30](https://github.com/adramelech/MyXterm/pull/30)）。
- 为 curve25519-dalek 的一则安全公告更新了库；我们的构建并未使用受影响的代码（[#36](https://github.com/adramelech/MyXterm/pull/36)）。
- [隐私](/privacy)页面现在写明了 Cloudflare Web Analytics，它不设置 Cookie（[#35](https://github.com/adramelech/MyXterm/pull/35)、[#39](https://github.com/adramelech/MyXterm/pull/39)）。
- **RDP 复制粘贴预览（仍在评审中，尚未合并）：** 在远程会话中复制多个文件时，Mac 剪贴板上只放进了首个文件，所以 Finder 只粘贴了一个文件。现在每个文件都会放到剪贴板上，写入不完整时会报告为错误。该问题是在对 Windows Server 2022 的实机测试中发现的（[a0cfb84](https://github.com/adramelech/MyXterm/commit/a0cfb84)）。

## 尚未测试

GitHub 上的 macOS 和 Windows 测试运行暂时被跳过；这些改动只通过了 Linux 的运行。代理、SCP 和“在多台主机上运行”都没有在 Windows 或 Linux 上手动试过，它们的新界面也没有在运行中的应用里检查过。SCP 还没有接触过真实的网络设备，通过系统 OpenSSH 引擎使用 SCP 也没有做过端到端测试。

试用过了吗？欢迎通过 [Issue](https://github.com/adramelech/MyXterm/issues) 告诉我们哪些能用。
