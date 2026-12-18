---
title: MyXterm 0.1.0-rc.3：更安全的 PROD 重新连接和可纯键盘操作的会话编辑器
slug: release-candidate-3
publish: 2026-12-04
kind: announcement
summary: RC3：PROD 重新连接需要按两次，Tab 可以到达会话编辑器的每个字段，文件冲突卡片更清晰，颜色对比度更高。
source: 232b734bf2ec
---

[MyXterm v0.1.0-rc.3](https://github.com/adramelech/MyXterm/releases/tag/v0.1.0-rc.3) 已于2026年12月4日发布在 GitHub 上，紧随 [RC2](/news/release-candidate-2) 之后。它修复了在 macOS 上手动测试 RC1 和 RC2 时发现的问题，其中大多数出现在一旦失误代价最高的地方：生产会话和键盘操作。它仍是预发布版本，也是目前最新的候选版本。

## 下载与校验

在[发布页](https://github.com/adramelech/MyXterm/releases/tag/v0.1.0-rc.3)：适用于 Apple 芯片 Mac 的 `.dmg` 和 `.zip`，适用于 Windows x64 的 `.msi` 和便携版 `.zip`，以及适用于 Linux x64 的 `.deb`、`.rpm`、AppImage 和 `.tar.gz`。Mac 应用已签名并经 Apple 公证；Windows 和 Linux 的文件目前还没有代码签名。请用 `SHA256SUMS` 校验每个文件（[方法](/articles/is-myxterm-safe-to-install)）。

## 已修复

### PROD 重新连接需要按两次

连接断开后，只按一次 **R** 或点击一次“重新连接”，PROD 会话就会再次连接。现在首次按键只是“预备”，状态栏会显示“PROD：再按一次 R，或点击‘重新连接’”。只按 **Enter** 绝不会重新连接 PROD，按 **Esc** 会取消预备状态。其他会话仍然按一次就会重新连接（[#124](https://github.com/adramelech/MyXterm/pull/124)）。来自工作区的冷 PROD 标签页现在只用 **Tab** 在它的卡片和“连接”之间移动。

### Tab 可以到达会话编辑器的每个字段

在“新建会话”中，Tab 会跳过用户名和端口，然后在环境标签选项之间打转，所以不用鼠标就无法创建会话。现在 Tab 会按屏幕上的顺序移动，方向键用于在一组标签选项中进行选择（[#128](https://github.com/adramelech/MyXterm/pull/128)）。

### 文件冲突卡片会说明位置，Esc 可用

当下载或上传遇到已存在的文件时，卡片会写出 `user@host:port`，完整保留文件名，只缩短文件夹路径。按 **Esc** 会选择安全的按钮（“跳过”，删除时则是“取消”）。远程文件名中的控制字符和双向文字字符会被显示出来，而不是被解释执行，因此精心构造的文件名无法伪装自己（[#127](https://github.com/adramelech/MyXterm/pull/127)）。

### 去掉 PROD 标记时会明显地询问

第二次点击“保存”是有意设计的，但很容易被忽略。现在按钮改为“确认保存”和“确认并连接”（[#127](https://github.com/adramelech/MyXterm/pull/127)）。

### 关闭忙碌的本地 Shell 时重新询问

RC2 可能会在不询问的情况下关闭正在运行程序的 Shell。已修复（[#122](https://github.com/adramelech/MyXterm/pull/122)）。

## 新增

- 标签页菜单中的“重新打开已关闭的标签页”，可恢复最近十个标签页；导入在写入任何内容之前会先显示摘要（[#122](https://github.com/adramelech/MyXterm/pull/122)）。

## 改进

- **高对比度：**终端的每种颜色都至少达到 7:1；**F2 重命名**可以撤销（[#122](https://github.com/adramelech/MyXterm/pull/122)）。
- 对安装包的发布检查再也不会意外通过（[#121](https://github.com/adramelech/MyXterm/pull/121)）。

## RC3 中的已知问题

- 对文件夹执行“全部打开”时，会一次启动所有连接，而不是一次四个；用完一次性密码后，也不会暂停其余连接（[#130](https://github.com/adramelech/MyXterm/pull/130)）。
- 在 macOS 上打开约 47 个标签页时，新建标签页可能因“Too many open files”而失败（[#129](https://github.com/adramelech/MyXterm/pull/129)）。

这两项修复都已合并，并包含在[预览版](https://github.com/adramelech/MyXterm/releases)中，将出现在下一个候选版本里。

## 已测试和尚未测试

- 手动测试过：macOS 上的 RC3（这次测试发现了上述已知问题），以及 Ubuntu 26.04 的 X11 下的 RC3 `.deb`：终端、剪贴板、西里尔字母输入、2 倍缩放、深色主题。
- 上述修复都有自动化测试；冲突卡片还没有在真实的 SFTP 服务器上试过。
- 未手动测试：Windows（仅 CI）、Wayland、Intel Mac。

要管理大量 SSH 会话？我们的[指南](/docs/guides/manage-many-ssh-sessions)介绍了文件夹和环境。你发现的任何问题，请告诉我们：[GitHub Discussions](https://github.com/adramelech/MyXterm/discussions)。
