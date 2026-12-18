---
title: “文件”面板和双面板 Commander
slug: files-and-commander
publish: 2026-12-21
summary: 通过终端自己的连接使用 SFTP，传输在校验通过后才算完成，以及支持 Total Commander 按键的双面板 Commander。
source: f5ae291d08c0
---

在 MyXterm 中打开 SSH 标签页后，它旁边的“文件”面板（Files）通过同一个连接工作：不需要第二次登录，也不会再问一次主机密钥。本文介绍它的工作方式，以及传输“完成”意味着什么。

## 使用标签页自己连接的“文件”面板

最初的版本在 2026年11月27日加入，使用系统 OpenSSH 的控制套接字（[6001002](https://github.com/adramelech/MyXterm/commit/6001002)）。11月28日，它也支持了内置 SSH 引擎，此时 SFTP 会作为标签页连接上的一个新通道打开（[588d0bf](https://github.com/adramelech/MyXterm/commit/588d0bf)）。如果这个通道失败，只有“文件”面板会提示，并提供“重新连接”。终端继续正常工作。

“文件”面板现在也会自动打开。SSH 标签页的 shell 就绪后，MyXterm 会悄悄尝试 SFTP。在 Linux 或 Unix 服务器上，面板会打开你的主目录。在不支持 SFTP 的交换机、路由器或防火墙上，它保持关闭，也不报错。如果你在这类设备上手动打开它，它会提示“此设备不支持 SFTP”。“视图 > 自动打开文件”可以关闭这一行为。

面板绑定在明确的主机和身份上。它从不根据提示符文本去猜你在哪里。

## 传输完成意味着什么

只有经过检查之后，传输才会被报告为完成（[b58a6f4](https://github.com/adramelech/MyXterm/commit/b58a6f4)，[f7290fc](https://github.com/adramelech/MyXterm/commit/f7290fc)）：

1. 数据先写入目标旁边一个新建的、随机命名的隐藏临时文件。已有的文件绝不会被写入。
2. 检查大小和修改时间。SHA-256 校验默认开启：它通过同一个连接运行 `sha256sum` 或 `shasum`，路径通过 stdin 传入，绝不出现在命令行上。
3. 只有这时文件才会移动到位。新名称不会覆盖在此期间出现的文件，而替换时会保留旧文件的权限。

如果目标已存在，会出现一张卡片，写明主机和完整路径，并列出两边的大小和日期。它提供“跳过”、“重命名”、“仅较新的”和“覆盖”，批量传输时还可以“应用到全部”（[101c56d](https://github.com/adramelech/MyXterm/commit/101c56d)）。复制文件夹时会包含其中的所有内容，从不跟随链接，遍历在 100,000 个项目或 64 层时停止，并会明确告知（[170bbf8](https://github.com/adramelech/MyXterm/commit/170bbf8)）。

## Commander

11月28日加入了“工具 > 在 Commander 中打开”（[f6e63d2](https://github.com/adramelech/MyXterm/commit/f6e63d2)）。它会打开一个标签页，左边是本机，右边是服务器，通过 SSH 标签页现有的连接工作。按键沿用 Total Commander：Tab 切换面板，F5 复制，F6 移动，F7 创建文件夹，F8 删除，F2 重命名。你也可以在面板之间拖动文件。

每次复制、移动和删除都会显示一张写明双方的卡片，在生产环境中还需要再按一次。移动时，只有在对应的副本校验通过之后才会删除每个原文件。本地删除在 macOS 15 及更高版本上会放入废纸篓，在安装了 `gio` 的 Linux 上也是如此。其他情况下，卡片会说明删除是永久的。“文件”面板和 Commander 共用一个传输队列，各自从自己的窗格获取环境（[01089ff](https://github.com/adramelech/MyXterm/commit/01089ff)）。

## 限制

截至 2026年11月28日，Windows 上的 SFTP 需要内置引擎，而且还没有人在 Windows 或 Linux 上用肉眼检查过 Commander。传输功能都标记为部分完成（[features.toml](https://github.com/adramelech/MyXterm/blob/main/docs/features.toml) 中的 SFTP-001、SFTP-005 和 XFER-002）。
