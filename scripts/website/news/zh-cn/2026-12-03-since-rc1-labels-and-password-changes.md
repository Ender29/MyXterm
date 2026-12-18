---
title: RC1 之后：自定义环境标签、密码更改和更多修复
slug: since-rc1-labels-and-password-changes
publish: 2026-12-03
kind: announcement
summary: 自定义环境标签、已保存密码的“更改”和“忘记”、更严格的 PROD 粘贴保护以及 RDP 修复。现已进入预览版，下一步进入 RC2。
source: e790c9a5a601
---

以下内容都是在 [RC1](/news/release-candidate-1) 构建之后，于2026年12月3日合并到主分支的。它们已包含在最新的预览版 [preview-1843de1](https://github.com/adramelech/MyXterm/releases/tag/preview-1843de1) 中，并将出现在 RC2 里。RC2 正在准备中，尚未发布。其中两项是在 [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions) 中提出的，谢谢你们。

## 新增

- **你自己的环境标签**（[#105](https://github.com/adramelech/MyXterm/pull/105)，由 [#86](https://github.com/adramelech/MyXterm/discussions/86) 提出）。在“设置 > 主机 > 环境标签”中可以添加 DEV、QA 或客户名称之类的标签，每个标签都有颜色和“类生产环境”开关。类生产环境的标签会获得 PROD 的全部防护：粘贴保护、不自动重新连接、PROD 身份栏。PROD 本身仍是内置的。如果标签文件无法读取，所有自定义标签在恢复读取之前都按类生产环境处理，并会给出提示。
- **更改和忘记已保存的密码**（[#101](https://github.com/adramelech/MyXterm/pull/101)，由 [#87](https://github.com/adramelech/MyXterm/discussions/87) 提出）。在会话编辑器的“登录方式”下：“更改密码…”会打开两个遮盖输入的字段，“忘记密码”需要按两次，并会从系统钥匙串中删除该密码。“凭据”窗口中的按钮也采用同样的名称。
- macOS 上的 **Option 作为 Meta**（左 Option、右 Option 或两者），以及 Windows 和 Linux 上的 **Alt 作为 Meta**，默认都关闭（[#106](https://github.com/adramelech/MyXterm/pull/106)）。
- macOS“窗口”菜单中的**标签页左移**和**标签页右移**（[#106](https://github.com/adramelech/MyXterm/pull/106)）。

## 已修复

- **输错后记住此密码。**如果你勾选了它，先输错密码、再输入正确的密码，就不会保存任何内容。现在第二次尝试时，勾选状态会保留（[#101](https://github.com/adramelech/MyXterm/pull/101)）。
- **PROD 粘贴保护。**以换行结尾的单条命令会直接发送到 PROD 会话并在那里执行。现在，无论是哪种换行符，只要粘贴内容含有换行，PROD 都会先询问（[#102](https://github.com/adramelech/MyXterm/pull/102)）。
- **调整大小后的 RDP。**调整标签页大小后，xrdp 桌面可能一直是黑屏（[#97](https://github.com/adramelech/MyXterm/pull/97)）。
- **通过 RDP 剪贴板传输大文件。**16 MB 的文件始终无法到达，也不会出现错误。现在大文件可以到达，标签页会显示进度，失败时会指出文件名和原因（[#103](https://github.com/adramelech/MyXterm/pull/103)）。
- **含空格的 RDP 用户名**或含非拉丁字母的用户名，例如 Windows 账户“John Smith”，原先会被拒绝（[#117](https://github.com/adramelech/MyXterm/pull/117)）。
- **Shift+F10** 现在会传给终端中的程序；对普通网址 **Cmd-click** 时会先询问再打开；筛选到只剩一台已保存的主机时，按 **Enter** 即可打开它，PROD 除外；关闭空闲的本地 Shell 时不再要求确认（[#106](https://github.com/adramelech/MyXterm/pull/106)）。
- “关于”窗口现在显示新的 Trail 图标（[#110](https://github.com/adramelech/MyXterm/pull/110)）。

## 尚未测试

以下内容只通过自动化测试检查过，没有在运行的应用中验证：

- 标签设置页在屏幕上的显示效果，包括深色、浅色和高对比度；
- 在任一 SSH 引擎上的“更改”和“忘记”，以及输错后的“记住”流程；
- 真实 PROD 会话中的粘贴保护，以及在 Windows 和 Linux 上的表现；
- 针对 Windows 服务器的大文件复制（xrdp 调整大小的修复已在 CI 中用真实的 xrdp 测试过）；
- 在真实键盘上测试 Option 作为 Meta，以及在 Windows 自带客户端和 Remmina 中测试含空格的 RDP 用户名。

试用了预览版吗？请在 [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions) 告诉我们哪些正常、哪些不正常。
