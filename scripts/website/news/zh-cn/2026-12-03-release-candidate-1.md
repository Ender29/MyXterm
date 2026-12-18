---
title: MyXterm 0.1.0 候选版本 1 发布
slug: release-candidate-1
publish: 2026-12-03
kind: announcement
summary: 首个候选版本 v0.1.0-rc.1：已签名并经公证的 Mac 应用、Windows 和 Linux 安装包，以及12月1日以来的所有更新。
source: c9dbda3c0002
---

[MyXterm v0.1.0-rc.1](https://github.com/adramelech/MyXterm/releases/tag/v0.1.0-rc.1) 已于2026年12月3日发布在 GitHub 上。候选版本是指：如果测试没有发现严重问题，我们就会把它作为 0.1.0 发布。它仍是预发布版本，目前还没有稳定版。

## 下载

| 系统 | 文件 |
|---|---|
| macOS（Apple 芯片） | `.dmg`、`.zip`，或 `brew install --cask adramelech/tap/myxterm@rc` |
| Windows（x64） | `.msi`、便携版 `.zip` |
| Linux（x64） | `.deb`、`.rpm`、AppImage、`.tar.gz` |

Mac 应用已使用我们的 Developer ID 签名并经 Apple 公证（[新闻](/news/mac-signed-and-notarized)）。Windows 和 Linux 的文件目前还没有代码签名，所以 Windows SmartScreen 会发出警告：点击“更多信息”（More info），再点“仍要运行”（Run anyway）。请用 `SHA256SUMS` 校验每个文件。发布页中还附带一个用于提交 Store 的 Microsoft Store 安装包（`.msix`）；MyXterm 目前还不在 Store 中。已保存的会话、设置和钥匙串条目会从之前的预览版沿用。

## 自上次发文以来新增

- **工作区：**按名称保存标签页、拆分窗格和标题，并将它们作为冷标签页重新打开，只有在你要求时才会连接。可选：启动时恢复上次的会话，以及一次打开整个文件夹或所选内容（[#70](https://github.com/adramelech/MyXterm/pull/70)）。
- **标签页中的 RDP：**默认使用内置客户端，因此 Mac 无需微软的应用（[#93](https://github.com/adramelech/MyXterm/pull/93)）；支持 xrdp 等不带 NLA 的服务器，以及 GNOME 的图形管线（[#28](https://github.com/adramelech/MyXterm/pull/28)）；支持文本和文件的复制粘贴（[#74](https://github.com/adramelech/MyXterm/pull/74)）。
- **选中即复制**，以及用鼠标按键粘贴，两者默认都关闭（[#95](https://github.com/adramelech/MyXterm/pull/95)）。
- **崩溃报告**只保存在你的电脑上，下次启动时会给出提示。不会向任何地方发送数据（[#83](https://github.com/adramelech/MyXterm/pull/83)）。
- **已签名的更新通知：**更新签名密钥已内置，RC1 的更新元数据也已签名，因此 RC1 能够得知下一个版本的发布（[#94](https://github.com/adramelech/MyXterm/pull/94)）。
- **Trail** 图标出现在 Dock、Finder、“开始”菜单和 Linux 启动器中（[#96](https://github.com/adramelech/MyXterm/pull/96)、[#108](https://github.com/adramelech/MyXterm/pull/108)）。
- **幕后工作：**覆盖整个应用的威胁模型（[#92](https://github.com/adramelech/MyXterm/pull/92)），以及在每次 CI 运行中对终端和 ZMODEM 解析器进行模糊测试，这发现了一个文件名相关的缺陷（[#85](https://github.com/adramelech/MyXterm/pull/85)、[#91](https://github.com/adramelech/MyXterm/pull/91)）。

## 已修复

- **SSH 流量控制。**当快速的服务器发送数据的速度超过繁忙标签页的处理能力时，内置引擎会关闭通道。现在改为让服务器等待（[#80](https://github.com/adramelech/MyXterm/pull/80)）。密码短语检查也不再拖慢其他标签页（[#75](https://github.com/adramelech/MyXterm/pull/75)）。
- **保存到一半时崩溃，已保存的文件也不会损坏**，损坏的设置文件会被单独保留，而不是丢失（[#73](https://github.com/adramelech/MyXterm/pull/73)）。
- 在 macOS 上保存凭据可能导致窗口卡死（[#99](https://github.com/adramelech/MyXterm/pull/99)）。
- PROD 对话框现在可以完全用键盘操作（[#104](https://github.com/adramelech/MyXterm/pull/104)）。
- Linux 便携版安装包启动即崩溃（[#107](https://github.com/adramelech/MyXterm/pull/107)）。
- 同一主机不同端口的两个 RDP 会话现在会打开各自独立的标签页（[#100](https://github.com/adramelech/MyXterm/pull/100)）。

## RC1 中的已知问题

自定义环境标签、更改或忘记已保存的密码，以及对 PROD 粘贴保护、RDP 调整大小、RDP 剪贴板中的大文件和含空格的 RDP 用户名的修复，都是在 RC1 之后才合并的。它们已包含在最新的预览版中，并将出现在 RC2 里。[下一篇文章](/news/since-rc1-labels-and-password-changes)里有详细说明。

## 尚未测试

- 在 Windows 和 Linux 上手动测试 RC1 的文件：目前只有 CI 会安装并启动它们；手动测试用的是 RC1 之前的构建。
- 在干净的 Mac 上运行 `brew install` 命令。
- 从 RC1 到更新版本的更新通知：这需要 RC2。

发现问题了吗？请在 [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions) 告诉我们。
