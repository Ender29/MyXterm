---
title: X11 转发、SSH 密钥标签页，以及在干净系统上就能开始的下载
slug: x11-forwarding-and-ssh-keys
publish: 2026-11-30
kind: announcement
summary: 两种 SSH 引擎都支持 X11 转发，新的 SSH 密钥标签页可生成并部署密钥，每次合并后自动发布预览版，同时修复了 Windows 和 macOS 的下载问题。
source: a97b0713b782
---

以下全部内容都在2026年11月30日合并进了主分支。新功能都是初步实现，标记为部分完成。X11 转发、SSH 密钥标签页和 SFTP 的修复将进入下一个预览版；其他修复已经包含在 11 月 30 日的[预览版](/download)中。

## 新增

### X11 转发

会话的高级设置中新增了 **X11 转发**，其下是 **受信任的 X11**（[#50](https://github.com/adramelech/MyXterm/pull/50)）。

- 默认为不受信任：远程 X 程序受 X SECURITY 扩展限制，绝不会被悄悄提升为受信任。
- 两种 SSH 引擎都支持。内置引擎会在每个 X 连接上校验一个随机 cookie，通过之后才会有任何数据到达你的 X 服务器。
- MyXterm 会自动找到你的 X 服务器（XQuartz、Xorg、XWayland、WSLg、VcXsrv、X410）。找不到时，窗格会说明原因。
- 把 PROD 会话设为受信任时，需要再按一次保存确认。

已在 macOS 上用 XQuartz 连接 Ubuntu 服务器手动验证，并在 CI 中让两种引擎对真实的 OpenSSH 服务器和 Xvfb 进行测试。[详细说明](https://github.com/adramelech/MyXterm/blob/main/docs/user/X11_FORWARDING.md)。

### SSH 密钥和 known_hosts

**工具 > SSH 密钥和 known_hosts**（[#51](https://github.com/adramelech/MyXterm/pull/51)）：

- **密钥**：列出 `~/.ssh` 中的密钥，显示类型、指纹、证书到期时间和存在的问题，例如与私钥不匹配的 `.pub`。私钥永远不会被显示或复制。
- **生成** Ed25519、ECDSA 或 RSA 密钥。已有的文件绝不会被覆盖。
- **SSH 代理**：你的 ssh-agent 或 Pageant 当前持有的密钥。
- **已知主机**：过滤并删除条目。你需要输入指纹的末尾部分来确认；其他每一行都保持原样。
- **部署…** 通过已打开的 SSH 标签页，把公钥添加到主机的 `authorized_keys` 中，无需再次登录（[#52](https://github.com/adramelech/MyXterm/pull/52)）。卡片会先显示账户和主机密钥；该文件绝不会被重写。仅限内置引擎的标签页。

### 构建与项目

- 现在每次合并到 main，都会发布一个未签名的预览版，但只有在全部八个安装包都通过检查时才会发布（[#56](https://github.com/adramelech/MyXterm/pull/56)）。应用的更新程序从不推送预览版。
- MyXterm 这个名称已在 Microsoft Store 中保留，Store 安装包也已构建完成（[#44](https://github.com/adramelech/MyXterm/pull/44)、[#45](https://github.com/adramelech/MyXterm/pull/45)）。尚未提交。
- 用户调研为功能列表新增了 10 项（[#47](https://github.com/adramelech/MyXterm/pull/47)），文档页面也已更新（[#49](https://github.com/adramelech/MyXterm/pull/49)）。

## 修复

- **在干净的 Windows 上，Windows 版下载无法启动**（提示“VCRUNTIME140.dll was not found”）。C 运行时已恢复为静态链接，构建过程也会检查这一点（[#48](https://github.com/adramelech/MyXterm/pull/48)）。已在 Windows Server 2022 上用 `--self-check` 验证。
- **macOS 版下载被报告为“已损坏”。** 现在整个应用都做了临时签名（ad hoc），因此 macOS 会显示常见的“无法验证”提示（[#54](https://github.com/adramelech/MyXterm/pull/54)）。
- **RDP 标签页中的听写和合成输入**到达 Windows 控制台时只剩几个零散的字母。已对 Windows Server 2022 实机验证（[#46](https://github.com/adramelech/MyXterm/pull/46)）。
- **慢速链路上的 SFTP** 不再在传输中途以“Timeout”失败，在链路停滞时“取消”也能生效。在模拟 50 ms 延迟的条件下，上传速度从 6.4 提升到 22.3 MiB/s（[#55](https://github.com/adramelech/MyXterm/pull/55)）。
- 内置 SSH 引擎会拒绝服务器自行打开的通道，除非是 MyXterm 请求的（[#50](https://github.com/adramelech/MyXterm/pull/50)）。
- “文件”面板的“..”行、对齐的列以及自动换行的起始页文字，只在 11 月 30 日的预览版中才进入了可下载的版本（[80e4ddb](https://github.com/adramelech/MyXterm/commit/80e4ddb)、[ef9d779](https://github.com/adramelech/MyXterm/commit/ef9d779)）。
- 一个不稳定的 CI 测试（[#59](https://github.com/adramelech/MyXterm/pull/59)）。

**评审中：** 终端链接、标签页菜单、日志设置、ZMODEM 和记住的密码。

## 尚未测试

Windows 10 和 11 桌面（目前只测过 Windows Server），以及手动测试的 Linux 安装包。通过真实广域网链路或从 Windows 进行的 SFTP。从 Windows 或 Linux 客户端使用 X11。Windows 上和实际屏幕上的 SSH 密钥标签页。针对网络设备的部署。屏幕上的 macOS 提示。Microsoft Store 的认证。

试用过了吗？欢迎通过 [Issue](https://github.com/adramelech/MyXterm/issues) 告诉我们哪些能用。
