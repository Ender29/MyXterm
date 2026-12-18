---
title: MyXterm 0.1.0-rc.5：修复 Windows 和 Linux 上的 Shift 快捷键、会话日志中的完整命令，以及能找到下一个候选版本的更新检查
slug: release-candidate-5
publish: 2026-12-04
kind: announcement
summary: RC5 修复了 Windows 和 Linux 上的 Shift 快捷键、纯文本日志中的长命令以及更新检查。RC1 到 RC4 不会收到 RC5 的通知，需要手动下载一次。
source: 45a379546f85
---

[MyXterm v0.1.0-rc.5](https://github.com/adramelech/MyXterm/releases/tag/v0.1.0-rc.5) 已于 2026年12月4日发布在 GitHub 上。它修复了在 Linux 上测试 [RC4](/news/release-candidate-4) 时发现的问题：键盘快捷键、纯文本会话日志和更新检查。它仍是预发布版本，目前还没有稳定版。

## 在用 RC1 到 RC4？请手动获取一次 RC5

在默认设置下，RC1 到 RC4 不会得知 RC5 的存在：到目前为止，MyXterm 的每个版本都是预发布版本，而它们只有在“包括预览版”打开时才会查找预发布版本，默认并未打开。你可以从[下载页面](/download)手动下载一次 RC5，也可以打开“帮助 > 更新…”，打开“包括预览版”，再点击“立即检查”。从 RC5 开始，候选版本默认就能找到更新的候选版本。

## 下载与校验

在[发布页面](https://github.com/adramelech/MyXterm/releases/tag/v0.1.0-rc.5)可以找到：适用于 Apple 芯片 Mac 的 `.dmg` 和 `.zip`，适用于 Windows x64 的 `.msi` 和便携版 `.zip`，适用于 Linux x64 的 `.deb`、`.rpm`、AppImage 和 `.tar.gz`。Mac 版应用已签名并经 Apple 公证；Windows 和 Linux 的文件暂未代码签名，所以 Windows SmartScreen 会弹出警告。请对照 `SHA256SUMS` 校验每个文件（[方法](/articles/is-myxterm-safe-to-install)）。在 Mac 上，`brew install --cask adramelech/tap/myxterm@rc` 同样可以安装 RC5。

## 已修复

### Windows 和 Linux 上的 Shift 快捷键

Ctrl+Shift+, 会向 Shell 输入 `<`，而不是打开设置；Alt+Shift+= 和 Alt+Shift+- 也无法拆分窗格。Windows 和 Linux 在 Shift 加标点键时，上报的是不带 Shift 的上档字符，所以这些快捷键始终匹配不上。现在它们也能匹配这种形式，Shell 也不会再收到那个字符。macOS 没有变化（[#133](https://github.com/adramelech/MyXterm/pull/133)）。

### 纯文本会话日志中的长命令

比窗格更宽的命令会被存成乱码，末尾覆盖在提示符上：日志不知道窗格的宽度。现在日志会在每次调整大小时跟随宽度，并按屏幕显示的样子重放行编辑：换行的命令在日志里就是一行。已用录制的 bash 和 zsh 会话测试（[#135](https://github.com/adramelech/MyXterm/pull/135)）。

### 更新检查

- 候选版本现在默认会查找更新的候选版本。稳定版仍然只获取稳定发行版；你自己的选择和管理员的策略仍然优先。
- 在已签名的发行版中，选取最高版本，而不是 GitHub 列出的第一个。
- 在 Linux 上，已安装 `.deb` 的计算机上的 `.tar.gz` 副本，不再被误认为是 `.deb` 安装（[#136](https://github.com/adramelech/MyXterm/pull/136)）。

## 已改进

- “新建文件”模式下的纯文本日志，现在会带上标明会话、主机和时间的页眉和页脚行。“设置 > 日志 > 页眉和页脚行”默认开启，已有的设置也一样。原始日志没有变化（[#135](https://github.com/adramelech/MyXterm/pull/135)）。

## 已知问题

- 在 Alt+Shift 用于切换键盘布局的系统上，无法输入同时用到 Alt 和 Shift 的快捷键：系统会先截获它们。请改用标签页菜单、“窗格”菜单或命令面板（BUG-048，未解决）。
- 新增的形式使用美式键盘布局的字符；例如在德语布局上，Ctrl+Shift+, 仍然无法打开设置。

## 尚未测试

- 在 Windows 11 上的手动测试：实验室机器仍在配置中。在 Windows 上，这些修复目前只经过 CI 验证；更新方面的修复已在 Linux 上实机验证。
- 在应用内安装更新。
- 美式以外的键盘布局，以及 Wayland：Linux 快捷键是在 X11 下用模拟按键验证的。
- 来自真实 SSH 会话的会话日志，以及在 macOS 上对这些修复的手动复测。

发现了问题？请在 [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions) 告诉我们。
