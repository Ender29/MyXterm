---
title: “主机”页面与会话树
slug: hosts-page-and-sessions-tree
publish: 2026-11-30
summary: 你在 MyXterm 中首先看到的地方：带卡片视图和列表视图的“主机”页面，以及带文件夹、类型图标、拖放和撤销的会话树。
image: assets/shots1120/hosts-dark.png
image_alt: 深色主题的“主机”窗口，左侧是“会话”侧边栏，卡片带有 PROD、STG 和 LAB 标记。
image_caption: 深色主题下的“主机”页面和“会话”侧边栏。均为虚构的演示数据。
source: f0871b475c7b
---

> 更新，2026年12月5日：MyXterm 已不再处于 pre-alpha 阶段。它现在是候选版本 0.1.0-rc.5，尚无稳定版。请参阅[发行说明](/docs/changelog)。

MyXterm 是一款免费开源（Apache-2.0）的工作站，面向整天泡在终端里的人：本地 Shell、SSH、文件传输、隧道和串口控制台集中在一个窗口里，支持 macOS、Windows 和 Linux。它用 Rust 编写，基于 GPUI 工具包，目前处于 pre-alpha 阶段。它在 macOS 上开发和运行，Windows 和 Linux 的构建来自 CI，目前还没有已签名的版本。这个每周系列会逐篇介绍应用的一个部分，并附上对应提交的链接。

首篇讲的是你登录后首先到达的地方：你要连接的那些机器的列表。

## “主机”页面

“主机”标签页固定为首个标签页。它于 2026年11月27日加入（[a18d5de](https://github.com/adramelech/MyXterm/commit/a18d5de)），并在 11 月 28 日重新设计（[8b14f13](https://github.com/adramelech/MyXterm/commit/8b14f13)）。每个已保存的会话是一张紧凑的卡片，显示名称、地址和跳板链（`bastion01 › ops@192.0.2.30`），以及一个环境标记。卡片按文件夹分组，每个分组的标题会汇总其中的内容，生产环境排在最前。

有一条规则比看上去更重要：单击只会选中卡片，双击或按 Enter 才会连接。误点一下不会打开生产会话。主机超过 200 台时，页面默认切换为虚拟化的列表视图，并带有“卡片 / 列表”切换开关（[17d62a0](https://github.com/adramelech/MyXterm/commit/17d62a0)）。

## 会话树

侧边栏以树状结构展示同样的清单。11 月 28 日，它改用缓存索引（[4b07f1b](https://github.com/adramelech/MyXterm/commit/4b07f1b)）。只有当存储、过滤条件或已折叠文件夹的集合发生变化时，索引才会重建；树以虚拟化列表的方式绘制，每行高 28 px。在包含 867 个文件夹、10,000 个会话的虚构清单上，开发用 Mac 上构建索引大约需要 5 ms，过滤时每次按键的中位数约为 0.09 ms（[基准测试说明](https://github.com/adramelech/MyXterm/blob/main/benchmarks/results/2026-11-28-session-tree-index/README.md)）。运行中应用的帧时间尚未测量，所以这部分仍然只是目标。

同一天还带来了文件夹方面的工作：

- **真正的文件夹。** 空文件夹可以单独存在。每次创建、重命名、移动、解除分组或删除，都只对会话文件写入一次，并带有“撤销”提示（[bb29d69](https://github.com/adramelech/MyXterm/commit/bb29d69)、[9453a82](https://github.com/adramelech/MyXterm/commit/9453a82)）。
- **谨慎的删除。** 删除文件夹时会弹出一个面板，统计其中的会话、子文件夹、PROD 会话和已打开的标签页数量。面板会说明凭据不会被删除，并且默认选中“取消”。
- **拖放**适用于单个会话、文件夹或多选的内容（Cmd/Ctrl-点击、Shift-点击），此外还有“移动到…”、剪切和粘贴、悬停时自动展开，以及按 Esc 取消（[573219b](https://github.com/adramelech/MyXterm/commit/573219b)）。把文件夹拖进它自己会被拒绝。设置中的“锁定会话树”会阻止所有移动。
- **每种连接类型一个图标。** SSH、mosh、Telnet、本地 Shell、串口、RDP、VNC、SFTP 和 FTP 各有自己的图标，提示文字会用文字写明“Telnet · 未加密”（[964923b](https://github.com/adramelech/MyXterm/commit/964923b)）。

会话树可以完全用键盘操作。方向键移动，左右键折叠和展开，Enter 打开，Shift+F10 打开该行的菜单，直接输入文字会回到过滤框。

## 尚未完成

截至2026年11月28日，文件夹还不会把默认设置传递给其中的会话。图标集也还没有在每种尺寸和主题下做过渲染检查。这两项都在 [features.toml](https://github.com/adramelech/MyXterm/blob/main/docs/features.toml)（SESS-002）中跟踪。
