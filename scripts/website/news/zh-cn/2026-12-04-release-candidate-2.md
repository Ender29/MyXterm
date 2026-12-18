---
title: MyXterm 0.1.0-rc.2：自定义环境标签和密码更改
slug: release-candidate-2
publish: 2026-12-04
kind: announcement
summary: RC2 新增自定义环境标签、已保存密码的“更改”和“忘记”、更严格的 PROD 粘贴保护以及 RDP 修复。macOS 版已签名并经公证。
source: 83979e32926c
---

[MyXterm v0.1.0-rc.2](https://github.com/adramelech/MyXterm/releases/tag/v0.1.0-rc.2) 已于2026年12月4日发布在 GitHub 上，比 RC3 早了几秒钟。它是 RC1（[新闻](/news/release-candidate-1)）加上12月3日合并的所有内容，详细说明见我们的文章 [RC1 之后](/news/since-rc1-labels-and-password-changes)。它仍是预发布版本，目前还没有稳定版。如果你今天要安装，请选择 [RC3](/news/release-candidate-3)，它修复了下面列出的已知问题。

## 下载与校验

[发布页](https://github.com/adramelech/MyXterm/releases/tag/v0.1.0-rc.2)提供：适用于 Apple 芯片 Mac 的 `.dmg` 和 `.zip`，适用于 Windows x64 的 `.msi` 和便携版 `.zip`，以及适用于 Linux x64 的 `.deb`、`.rpm`、AppImage 和 `.tar.gz`。Mac 应用已使用我们的 Developer ID 签名并经 Apple 公证。Windows 和 Linux 的文件目前还没有代码签名，所以 Windows SmartScreen 会在首次启动前发出警告。请用 `SHA256SUMS` 校验每个文件，例如运行 `shasum -a 256 -c SHA256SUMS --ignore-missing`；[如何校验下载的文件](/articles/is-myxterm-safe-to-install)。

## 新增

### 你自己的环境标签

各个团队给环境命名的方式不同：DEV、QA、UAT，或者客户的名称。现在可以在“设置 > 主机 > 环境标签”中添加你自己的标签，每个标签都有颜色和“类生产环境”开关。类生产环境的标签会获得 PROD 的全部防护：粘贴保护、不自动重新连接和 PROD 身份栏，这样客户的线上网络就能像你自己的生产环境一样受到保护（[#105](https://github.com/adramelech/MyXterm/pull/105)）。PROD 标记的工作方式请见[安全模型](/docs/security)。

### 已保存密码的“更改”和“忘记”

密码会定期轮换。会话编辑器中的“更改密码…”和“忘记密码”可以更新或删除系统钥匙串中的密码，而无需删除会话（[#101](https://github.com/adramelech/MyXterm/pull/101)）。

### Option 作为 Meta 和 Alt 作为 Meta

用于 Emacs 和 Shell 的按单词移动：macOS 上可选左 Option、右 Option 或两者，Windows 和 Linux 上是 Alt；默认关闭（[#106](https://github.com/adramelech/MyXterm/pull/106)）。

## 已修复

- **PROD 粘贴保护：**以换行结尾的单条命令会在 PROD 上立即执行。现在任何含换行的粘贴都会先询问（[#102](https://github.com/adramelech/MyXterm/pull/102)）。
- **记住此密码**在输错之后也能正常工作（[#101](https://github.com/adramelech/MyXterm/pull/101)）。
- **RDP：**调整大小后不再出现黑色桌面（[#97](https://github.com/adramelech/MyXterm/pull/97)），剪贴板中的大文件可以带着进度到达（[#103](https://github.com/adramelech/MyXterm/pull/103)），含空格的用户名也能使用（[#117](https://github.com/adramelech/MyXterm/pull/117)）。
- **Shift+F10** 会传给终端中的程序（[#106](https://github.com/adramelech/MyXterm/pull/106)）。

## 改进

- 对普通网址 **Cmd-click** 时会先询问再打开；筛选后只剩一台主机时，按 **Enter** 即可打开它，PROD 除外；macOS“窗口”菜单中新增**标签页左移**和**标签页右移**（[#106](https://github.com/adramelech/MyXterm/pull/106)）。
- “关于”窗口现在显示新图标（[#110](https://github.com/adramelech/MyXterm/pull/110)）。

## 已知问题，在 RC3 中修复

- 在某些 Shell 中，关闭本地 Shell 标签页时，即使有程序正在运行也可能不会询问（[#122](https://github.com/adramelech/MyXterm/pull/122)）。
- 在 PROD 上，连接断开后只按一次“重新连接”就会再次连接（[#124](https://github.com/adramelech/MyXterm/pull/124)）。
- 在新建会话中，Tab 会跳过用户名和端口字段（[#128](https://github.com/adramelech/MyXterm/pull/128)）。

## 尚未测试

- RC1 和 RC2 在 macOS 上做过手动测试，上述问题就是这些测试发现的。在 Windows 上，CI 会安装并启动这些文件；还没有人在那里对 RC2 做过手动测试。
- 在桌面环境中手动测试 RC2 的 Linux 安装包。
- 针对 Windows 服务器的 RDP 剪贴板大文件。
- 从 RC1 到 RC2 的更新通知。

有疑问或遇到问题？请在 [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions) 告诉我们。
