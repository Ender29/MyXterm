---
title: MyXterm 0.1.1：终端有了滚动条
slug: myxterm-0-1-1-terminal-scrollbar
publish: 2026-12-07
kind: announcement
summary: 有用户反馈长输出没有滚动条，MyXterm 0.1.1 为终端加入了滚动条，并支持用 Shift+PgUp / Shift+PgDn 翻看回滚缓冲区。
source: 356fec8ec573
---

[MyXterm v0.1.1](https://github.com/adramelech/MyXterm/releases/tag/v0.1.1) 已发布在 GitHub 上。这是 [0.1.0](/news/myxterm-0-1-0) 之后的一次小更新：终端现在有了滚动条，Windows 上新开的标签页不再带着一段空白历史记录，滚动条滑块也能在按住拖动时一直跟随指针。感谢那位[在 issue #175 中报告缺少滚动条](https://github.com/adramelech/MyXterm/issues/175)的用户：输出超过一屏之后，既看不出自己滚到了哪里，也没有可以拖动的东西。

## 新增

- **终端右侧边缘的滚动条。** 它是绘制在输出内容之上的细长浮层，所以终端的大小和列数都不会变。它会在你滚动时、视图已回滚时以及指针移到它上面时出现，大约一秒后再次隐藏。
- **拖动滚动条**可以在回滚缓冲区中移动，**点击滚动条轨道**则翻一页。
- **Shift+PgUp 和 Shift+PgDn** 在所有操作系统上都可以在回滚缓冲区中翻一页。在 vim、less 和 htop 这类全屏程序中，这两个键会交给程序处理，也不会绘制滚动条。Shift+Home 和 Shift+End 有意没有绑定，因为 PowerShell 的行编辑器要用它们。
- **Intel Mac 安装包**现在由发布工作流本身生成，与 Apple 芯片版放在一起。0.1.0 发布时已经带有这个包，它是在打标签之后用同样的源代码补上的。

## 已修复

- 输出超过一屏时没有滚动条，也没有可以向回翻看的键盘操作（[#175](https://github.com/adramelech/MyXterm/issues/175)）。
- Windows 上新开的本地标签页在还没运行任何程序时就显示了一条满高的滚动条。原因是控制台在启动时清除空屏幕，终端因此在历史记录中留下了一个空白行。现在，只由空白行组成、且没有任何程序写入过的历史记录会被丢弃，所以在所有操作系统上，新标签页都没有历史记录（BUG-093）。
- 当指针移动事件在没有按住按钮的情况下上报时（来自远程桌面会话和自动化工具的输入），拖动滚动条滑块没有任何效果，因为首次出现这样的移动就结束了拖动。现在滑块会一直跟随指针，直到松开按钮（BUG-094）。

对用户而言没有其他变化：自 0.1.0 以来的其余提交都是测试、CI 和网站。[发行说明](/docs/changelog#v0.1.1)中有这一条目，[0.1.0 的已知限制](/docs/changelog#v0.1.0-limitations)依然适用。

## 尚未测试

- 滚动条以及 Shift+PgUp / Shift+PgDn 在各操作系统上的手动测试。目前只有自动化测试覆盖了它们。
- 在任何操作系统上手动测试拖动滑块。它由自动化测试覆盖。
- 在 Windows 上手动测试新标签页的修复。它由自动化测试覆盖，其中包括 CI 中真实的 Windows 控制台。
- 在 Intel Mac 上测试 Intel Mac 安装包。目前只在 CI 中启动过。

## 更新

请从[下载页面](/download)获取 0.1.1。它免费开源，不需要账户，也没有遥测。请对照 `SHA256SUMS` 校验每个下载文件（[方法](/articles/is-myxterm-safe-to-install)）。

终端里还缺了什么？请在 [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions) 发起讨论，或者[提交 issue](https://github.com/adramelech/MyXterm/issues)。我们通常会在几小时内回复，最迟几天，像这次这样的修复有时当天就能发布。接下来的计划见[路线图](/roadmap)：内置的 VNC 标签页计划在下一个版本中推出。
