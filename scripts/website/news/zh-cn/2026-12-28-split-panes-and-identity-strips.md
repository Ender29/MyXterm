---
title: 拆分窗格、同步输入和每个窗格一条身份栏
slug: split-panes-and-identity-strips
publish: 2026-12-28
summary: 每个标签页最多九个窗格共用一个 SSH 连接，同时向所有窗格输入且不会误碰生产环境，每个窗格都有一条身份栏。
image: assets/crops/split-detail.png
image_alt: 并排的两个本地 zsh 窗格，各有自己的身份栏。
image_full: assets/shots1120/terminal-split-dark.png
image_caption: 一个标签页中的两个窗格，各有自己的身份栏。虚构的演示数据。
source: 68c0f76f7f5e
---

拆分窗格于 2026年11月27日加入 MyXterm（[05543fd](https://github.com/adramelech/MyXterm/commit/05543fd)），每个窗格显示身份的方式在 11月28日经过了重新设计。

## 拆分

一个标签页最多容纳九个窗格，可以按列、按行或按网格排列（“更改拆分布局”可在其间切换）。

| 操作 | macOS | Windows 和 Linux |
|---|---|---|
| 向右拆分 | ⌘D | Alt+Shift+= |
| 向下拆分 | ⌘⇧D | Alt+Shift+- |
| 下一个 / 上一个窗格 | ⌘] / ⌘[ | 通过命令面板 |
| 关闭当前聚焦的窗格 | ⌘W | Ctrl+Shift+W |

你也可以点击窗格来让它获得焦点。在 SSH 标签页中，拆分会复用该标签页的连接，所以新窗格无需再次登录就能打开 shell。这一点已在一台实验室虚拟机上用三个窗格检查过。

关闭拆分中某个仍在运行的窗格时，会先询问，就像关闭含有活动会话的标签页一样。

## 同步输入

同步输入（macOS 上为 ⌘⌥I，Windows 和 Linux 上为 Ctrl+Shift+I）会同时向标签页的每个窗格输入：按键、输入法文本和已确认的粘贴。每个参与的窗格都会有轮廓线和 MULTI-INPUT 徽标，还有一条常驻的状态条，说明包含了多少个窗格，并带有“停止”按钮。

生产环境的窗格默认不参与。你需要有意地再点击一次才能把它们加入，并且会用单独的一圈标记显示哪些窗格参与，这样就不会与键盘焦点混淆（[cd56c0b](https://github.com/adramelech/MyXterm/commit/cd56c0b)）。同步输入现在也有了自己的颜色，不再使用 staging 的琥珀色，因此“向多个窗格输入”和“这是 staging”不会再看起来一样。

## 每个窗格一条栏

11月28日起，每个窗格的身份栏都以自己的环境标识和色带开头（[c281596](https://github.com/adramelech/MyXterm/commit/c281596)）。同一个标签页中可以并排放着一个 staging 窗格和一个生产窗格。标签页显示其中最严重的那个，状态栏则跟随当前聚焦的窗格。获得焦点的窗格用一条强调线标出，而不是在整个窗格外画一个框（[f8488b5](https://github.com/adramelech/MyXterm/commit/f8488b5)）。“文件”面板和 Commander 从各自的窗格获取环境，而不是从标签页获取（[01089ff](https://github.com/adramelech/MyXterm/commit/01089ff)）。

检查过程中发现了一个真实的缺陷：主目录路径很长时，macOS 临时文件夹中用于 OpenSSH 控制套接字的备用路径会超过 104 字节的套接字路径上限，ssh 因此报错“ControlPath too long”。MyXterm 现在会依次尝试候选路径，直到找到一个长度合适的，最后才使用经过所有者检查的 `/tmp`。

## 尚未完成

截至 2026年11月28日，拆分还是扁平的：没有嵌套的拆分树，不能按方向移动焦点，不能通过拖动调整大小，布局也不会被保存和恢复。这些都列在 [features.toml](https://github.com/adramelech/MyXterm/blob/main/docs/features.toml) 的 TERM-004 下。
