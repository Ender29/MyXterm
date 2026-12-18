---
title: 输出着色：标准、丰富两种方案，外加对比度保护
slug: output-colouring
publish: 2027-01-11
summary: MyXterm 会为普通终端输出中的错误、警告和状态变化着色。提供两种方案，支持网络设备的 syslog 严重级别，而且颜色必须始终清晰可读。
image: assets/crops/highlight-detail.png
image_alt: 本地终端日志，其中的错误、警告和状态变化已高亮显示。
image_full: assets/shots1120/terminal-highlight-dark.png
image_caption: 本地终端中的输出着色。虚构的演示数据。
source: fc376a57b5eb
---

网络工程师和系统工程师整天阅读的内容，大多是没有颜色的纯文本：syslog、`show` 命令、服务日志。MyXterm 可以按含义为这些输出着色。首个版本在 2026年11月28日 落地（[d0bad0f](https://github.com/adramelech/MyXterm/commit/d0bad0f)，基于 [5391e01](https://github.com/adramelech/MyXterm/commit/5391e01) 中的规则引擎），方案切换则在当天下午完成。

## 哪些内容会着色，哪些不会

开关位于“设置 > 终端 > 高亮输出”，默认开启。有三条规则，让它不会碍事：

- 只处理服务器保留默认颜色的文本。如果程序自己给输出上了色，就以程序的颜色为准。
- 全屏程序（备用屏幕）中不会绘制任何着色，所以 `vim`、`htop` 和 `less` 看起来和以前一样。
- 它只是屏幕上的装饰。复制出来的文本和会话日志都不会改变。

## 两种方案

最初的版本标记得太多。在包含 101 行样本的语料上，每 100 行大约会画出 160 个着色片段。这会让所有内容都像警报。11月28日，规则被拆分成两种方案（[5662d75](https://github.com/adramelech/MyXterm/commit/5662d75)、[27d72c6](https://github.com/adramelech/MyXterm/commit/27d72c6)）：

- **标准**（Standard，默认）：错误、警告、变为 up 或 established 的状态变化，以及低调显示的时间戳。在同一语料上，每 100 行 59 个片段。
- **丰富**（Rich，“设置 > 终端 > 丰富着色”）：在此基础上增加 IPv4 和 IPv6 地址、MAC 地址、接口名（如 `Gi0/1`、`eth0` 或 `ae1.100`）、URL 以及通用的成功类词汇。每 100 行 150 个片段。

日常用词不再被当作警报：`idle`、`notice`、`blocked`、`drop`、单独的 `down` 和 `0 errors` 不再被染成红色。

对于网络设备，形如 `%FACILITY-SEVERITY-MNEMONIC` 的 Cisco 和 Arista syslog 标记会按严重级别解读：0 到 3 为错误，4 为警告，5 到 7 保持原样（[90ccea3](https://github.com/adramelech/MyXterm/commit/90ccea3)）。起因是屏幕上的 `%LINK-3-UPDOWN` 没有着色。

## 对比度保护

这些颜色并不是固定的。每种含义（错误、警告、成功、地址、接口、URL）都映射到终端配色方案自身的某一种 ANSI 颜色，因此自定义配色方案也能保持一致。一种颜色在使用之前，必须相对背景达到 4.5:1 的对比度。如果达不到，就会交换普通与明亮两个变体；如果两者都不通过，就什么也不画。时间戳之类的弱化文本，则根据前景色和背景色推算，对比度不低于 5:1，而不是使用往往过暗的 ANSI 颜色 8。解析出的颜色按调色板缓存，因此每一帧都不需要重新计算任何东西。

## 尚未完成

截至 2026年11月28日：在应用中加载你自己的规则文件、按会话或按文件夹的开关、适用于 Junos、FortiOS、PAN-OS 和 Check Point 的规则集，以及帧时间基准测试。这些都是 [features.toml](https://github.com/adramelech/MyXterm/blob/main/docs/features.toml) 中 TERM-015 下尚未完成的条目。
