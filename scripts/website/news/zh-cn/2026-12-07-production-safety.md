---
title: 生产环境安全：时刻知道自己在哪台主机上
slug: production-safety
publish: 2026-12-07
summary: MyXterm 如何标记生产环境：每个窗格上的身份栏、用文字写出的 PROD、“连接到 PROD”提示，以及只按 Enter 无法通过的确认。
image: assets/crops/hosts-detail.png
image_alt: MyXterm“主机”页面：已保存的会话以卡片显示，每张卡片都有用户、地址以及 PROD 或 STG 标签。
image_full: assets/shots1120/hosts-dark.png
image_caption: 标有 PROD 和 STG 的主机卡片。虚构的演示数据。
source: 877ee61b6e49
---

大多数终端事故并不离奇：有人把正确的命令敲进了错误的窗口。MyXterm 认为，“这是哪台主机，是不是生产环境？”是界面在任何地方都必须回答的问题，而且不能只靠颜色来回答。下面介绍的大部分内容在 2026 年 11 月 27 日和 28 日上线。

## 身份栏

每个终端窗格都有一条无法隐藏的身份栏。自 11 月 28 日起，它以一块实心的环境标牌（PROD、STG、LAB 或你自己的标签）及其颜色条开头，后面是主机和各级跳板（[c281596](https://github.com/adramelech/MyXterm/commit/c281596)）。自 12 月 3 日起，你可以定义带颜色的自定义标签，标记为类生产环境的标签会获得 PROD 的全部保护措施（[#105](https://github.com/adramelech/MyXterm/pull/105)）。在拆分的标签页中，每个窗格都有自己的身份栏。标签页本身显示其中各窗格里最严重的环境，因此只要有一个生产窗格，整个标签页就按生产环境显示。

Telnet 会话会保留一块警告标牌，说明连接未加密。

## 选中不等于连接

- 在“主机”页面上，单击只是选中卡片。双击或按 Enter 才会连接（[8b14f13](https://github.com/adramelech/MyXterm/commit/8b14f13)）。
- 选中生产主机时，状态栏会显示它的身份，并用红色文字写出提示 **↩ 连接到 PROD**（[8cda239](https://github.com/adramelech/MyXterm/commit/8cda239)）。
- 命令面板只有在你的筛选结果恰好剩下一台时才会预选已保存的主机，而且从不预选生产主机。当按 Enter 就会这样连接时，面板底部会写出“连接到 PROD”（[326babf](https://github.com/adramelech/MyXterm/commit/326babf)、[b5bf93a](https://github.com/adramelech/MyXterm/commit/b5bf93a)、[#106](https://github.com/adramelech/MyXterm/pull/106)）。

## Enter 无法通过的确认

在生产环境中，确认卡片没有 Enter 默认项，所以条件反射式地按 Enter 不会有任何效果。按 Tab 可以到达每个按钮，Enter 只会按下当前有焦点的按钮（[#104](https://github.com/adramelech/MyXterm/pull/104)）。大多数卡片还要求对危险按钮再按一次。这条规则涵盖：

- 关闭带有活动会话的标签页或窗格（[258fce5](https://github.com/adramelech/MyXterm/commit/258fce5)）；
- 在“文件”面板中覆盖、删除和更改权限（[7ffb76b](https://github.com/adramelech/MyXterm/commit/7ffb76b)）；
- 在双面板 Commander 中复制、移动和删除（[f6e63d2](https://github.com/adramelech/MyXterm/commit/f6e63d2)）；
- 重新连接已断开的生产窗格：Enter 没有效果，R 或“重新连接”必须按两次（[bcb06b5](https://github.com/adramelech/MyXterm/commit/bcb06b5)、[#104](https://github.com/adramelech/MyXterm/pull/104)、[#124](https://github.com/adramelech/MyXterm/pull/124)）；
- 在生产会话中信任新的主机密钥（[fef3cb5](https://github.com/adramelech/MyXterm/commit/fef3cb5)）；
- 打开标有 PROD 的 RDP 或 VNC 会话（[5c7f4b9](https://github.com/adramelech/MyXterm/commit/5c7f4b9)）；
- 向生产窗格粘贴：任何带换行的粘贴都会先询问，因为换行会执行命令（[#102](https://github.com/adramelech/MyXterm/pull/102)）。

有些操作默认会把生产环境排除在外。同步输入（同时向一个标签页的所有窗格输入）会跳过 PROD 窗格，除非你有意再点一次把它们包含进来（[cd56c0b](https://github.com/adramelech/MyXterm/commit/cd56c0b)）。隧道不会替你选择承载主机，也不会通过 PROD 主机自动启动（[737b696](https://github.com/adramelech/MyXterm/commit/737b696)、[387de43](https://github.com/adramelech/MyXterm/commit/387de43)）。当文件夹中包含生产会话时，对它执行“全部打开”会先询问（[4b07f1b](https://github.com/adramelech/MyXterm/commit/4b07f1b)）。

对生产会话的某些修改会显示确切的变更内容，并需要再按一次“保存”：更改它的连接目标（主机、用户、端口、跳板机、密钥或凭据）、开启代理转发，或者降低它的环境级别（[b4ff64b](https://github.com/adramelech/MyXterm/commit/b4ff64b)）。

## 规则记录在哪里

这些规则来自界面规范中的生产环境安全一节（[UI_SPEC.md](https://github.com/adramelech/MyXterm/blob/main/docs/design/UI_SPEC.md)），每个功能都必须遵守。截至 2026 年 11 月 28 日，还没有可以做到例如“强制在生产窗格中记录日志”的策略文件。这在计划之中。
