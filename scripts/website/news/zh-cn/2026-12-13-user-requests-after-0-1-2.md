---
title: 0.1.2 之后用户提出的需求，以及我们做了什么
slug: user-requests-after-0-1-2
publish: 2026-12-13
kind: announcement
summary: 0.1.2 之后，你提出了字体、更清晰的文字、缩放和 VNC 的需求。这里列出 0.1.3 在 main 中已有的内容、正在进行的、已计划的，以及尚未测试的部分。
source: 1c1e1c1ff400
---

[0.1.2](/news/myxterm-0-1-2-mouse-and-jump-hosts) 已于 12月12日发布。此后你一直在 GitHub 和 Habr 上给我们留言，谢谢。下面是截至 2026年12月13日每项需求的进展。**0.1.3 尚未发布。**“新增”下的所有内容都只在 `main` 中。

## 新增

- **终端字体、字号和颜色**（[#225](https://github.com/adramelech/MyXterm/issues/225)，[#212](https://github.com/adramelech/MyXterm/issues/212) 中的字体部分，[PR #276](https://github.com/adramelech/MyXterm/pull/276)）。“设置 > 终端”中有字体选择器、默认字号和配色方案，配色方案不再跟随应用主题：自动、Night、Day、Night HC，另有两个新方案 Slate 和 Sand。
- **按住 Ctrl 并滚动鼠标滚轮进行缩放**（[#278](https://github.com/adramelech/MyXterm/issues/278)，[PR #283](https://github.com/adramelech/MyXterm/pull/283)），所有操作系统都支持。
- **更新检查默认开启**（[PR #274](https://github.com/adramelech/MyXterm/pull/274)）。元数据带有签名，不包含任何可识别你的信息，你也可以关闭它。更新绝不会在有活动会话时重启应用。
- **在 MyXterm 标签页中使用 VNC，也可以通过 SSH 隧道**（[PR #268](https://github.com/adramelech/MyXterm/pull/268)）。VNC 的剪贴板和已保存的密码还在开发中。

## 已修复

- **Windows 上的文字更清晰**（[#277](https://github.com/adramelech/MyXterm/issues/277)，[PR #283](https://github.com/adramelech/MyXterm/pull/283)）。关闭字体平滑后，文字发虚。现在文字不再模糊，终端单元格在所有操作系统上都对齐到整像素。同样只在 `main` 中。

## 进行中

修复已经写好；拉取请求已经提交，正在测试。

- 命令栏隐藏时无法移动窗口（[PR #284](https://github.com/adramelech/MyXterm/pull/284)，由 Habr 上的用户报告）。
- 在 Windows 10 1809 上，窗口无法拖动并会失去焦点（[#287](https://github.com/adramelech/MyXterm/issues/287)，[PR #290](https://github.com/adramelech/MyXterm/pull/290)）。
- 选择超过一屏的文字，以及用 Shift+点击扩展选区（[#275](https://github.com/adramelech/MyXterm/issues/275)，[PR #291](https://github.com/adramelech/MyXterm/pull/291)）。
- 含有 @ 符号的 SSH 用户名，例如 `a@b.com`（[#261](https://github.com/adramelech/MyXterm/issues/261)）。
- 记住“文件”的列表或网格视图，并且 SFTP 面板不再每次都重新打开（[#212](https://github.com/adramelech/MyXterm/issues/212)）。
- 新增一个设置，让 Ctrl+PgUp 和 Ctrl+PgDn 传给 vim，而不是切换标签页（[#201](https://github.com/adramelech/MyXterm/issues/201)）。

## 已计划

暂无日期。参见[路线图](/roadmap)。

- SSH 登录后的登录步骤：用 `su -` 或 `sudo -i` 切换为 root，密码取自系统钥匙串，绝不写入会话文件（[#292](https://github.com/adramelech/MyXterm/issues/292)）。
- RDP 保活，避免远程计算机在空闲时锁定（[#288](https://github.com/adramelech/MyXterm/issues/288)）。
- 在“文件”面板中用外部编辑器编辑远程文件（[#270](https://github.com/adramelech/MyXterm/issues/270)）。
- 用鼠标中键在新标签页中打开连接（[#259](https://github.com/adramelech/MyXterm/issues/259)）。
- ANSI 调色板（[#238](https://github.com/adramelech/MyXterm/issues/238)）。
- 手动调整会话顺序（[#228](https://github.com/adramelech/MyXterm/issues/228)）。
- 可以跳过关闭确认的选项（[#227](https://github.com/adramelech/MyXterm/issues/227)）。
- 多行粘贴之前显示剪贴板中的文本（[#226](https://github.com/adramelech/MyXterm/issues/226)）。
- 把一个标签页拖进当前标签页，并排查看两者，就像 Termius 那样（[#213](https://github.com/adramelech/MyXterm/issues/213)）。
- 记录所有命令（[#202](https://github.com/adramelech/MyXterm/issues/202)）。
- 在“设置”中完整重新绑定按键（[#201](https://github.com/adramelech/MyXterm/issues/201)）。

iOS 和 Android 的移动应用会在桌面应用稳定且功能完整之后推出。

## 等你回复

0.1.2 的三项修复需要报告者回复一句：SSH 密码登录（[#208](https://github.com/adramelech/MyXterm/issues/208)）、COM 串口卡死（[#217](https://github.com/adramelech/MyXterm/issues/217)）和小屏幕上的窗口（[#221](https://github.com/adramelech/MyXterm/issues/221)）。0.1.2 现在对你有效吗？在对应的 Issue 下简单评论一句就够了。

## 尚未测试

0.1.3 的大多数项目目前只有自动化测试覆盖。发布之前，我们会在 Windows 和 Linux 上手动测试。在那之前，请把它们视为未经测试。

## 告诉我们

发现问题，或者缺少什么功能？请[提交 Issue](https://github.com/adramelech/MyXterm/issues)，或在 [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions) 中发起讨论。我们通常会在几小时到几天内修复。
