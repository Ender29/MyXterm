---
title: MyXterm 不是终端模拟器，而是连接管理器
slug: not-a-terminal-a-connection-manager
publish: 2026-12-05
kind: announcement
summary: Ghostty、iTerm2 和 tmux 改善的是你本机上的 Shell。MyXterm 和 MobaXterm 一样，管理的是你与许多其他计算机之间的连接。
source: 02d47fc2bb29
---

第一次听说 MyXterm 的人，常常会问它和 Ghostty、iTerm2、WezTerm、Windows Terminal 或 tmux 相比如何。简短的回答是：它们都是好工具，但解决的是另一个问题。MyXterm 属于另一个类别，也就是 MobaXterm、SecureCRT 和 Royal TS 所在的类别。

## 终端模拟器

终端模拟器在你自己的计算机上绘制一个 Shell。Ghostty、iTerm2、Alacritty、WezTerm 和 Windows Terminal 在速度、字体、颜色和键盘处理上互相竞争。想连上服务器时，你要在其中输入 `ssh user@host`，和输入其他命令没有区别。终端并不知道这台服务器的存在，不知道它叫什么，需要哪把密钥，也不知道它运行的是生产环境。

## 终端复用器

tmux 和 GNU Screen 把一个终端拆分成多个窗口和窗格，并在你断开连接后让 Shell 继续运行。它们通常运行在服务器本身上。在 MyXterm 里它们同样好用：打开一个 SSH 标签页并启动 tmux，和在别处一样。

## 连接管理器

连接管理器从另一端出发：从你负责维护的那一列机器开始。MobaXterm、SecureCRT 和 Royal TS 就是这样的工具，MyXterm 也是。在 MyXterm 中：

- **已保存的会话。** 主机按文件夹组成树状结构，并有一个可搜索的“主机”页面，从十台到一万台都能容纳。每台主机都保存着自己的协议、端口、用户、密钥和选项。
- **一个窗口里的多种协议。** SSH、Telnet 和串口终端，RDP 和 VNC 桌面，全都在标签页中。
- **终端旁边的文件。** SFTP 面板在 SSH 终端旁边打开，并绑定到同一台主机和同一个用户。
- **隧道和跳板机。** 端口转发和代理为每个会话设置一次即可。
- **安全保管的凭据。** 已保存的密码留在系统钥匙串中（钥匙串、凭据管理器或 Secret Service），从不放在纯文本文件里。
- **始终看得见的正确主机。** 每个远程标签页都带有一条显示主机名称的栏，无法隐藏。会话可以标记为 PROD：它的标签页也会随之标记，鼠标粘贴等有风险的操作会被关闭，或先询问你。

终端模拟器让你的本地 Shell 更好用。连接管理器帮你在许多其他计算机上工作而不至于混淆。网络、安全和运维工程师一天中的大部分时间，都花在第二类工具上。

MyXterm 免费开源，支持 macOS、Windows 和 Linux，没有付费版。如果你从 MobaXterm 转过来，[对比页面](/mobaxterm-alternative)会告诉你哪些相同，哪些还缺失。各平台的版本见[下载页面](/download)。

## 新增

本文没有新增内容：它解释的是 MyXterm 是什么。

## 已修复

本文没有修复内容。

## 尚未测试

本文没有随附应用中的新内容。

有问题或想法？请在 [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions) 发起讨论，或在 [GitHub Issues](https://github.com/adramelech/MyXterm/issues) 报告 bug：你可以期待在几小时或几天内得到答复和修复。
