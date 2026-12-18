---
title: 网站，以及应用和网站中的无障碍
slug: website-and-accessibility
publish: 2027-04-05
summary: myxterm.org 是如何构建的（静态页面、严格的 CSP、可选择退出的 Google Analytics），以及 MyXterm 目前为键盘用户和对比度所做的工作，包括尚未完成的部分。
image: assets/crops/hosts-theme-high-contrast.png
image_alt: 带有环境标签的高对比度主题主机卡片。
image_full: assets/shots1120/hosts-high-contrast.png
image_caption: “高对比度”主题下的主机卡片。虚构的演示数据。
source: e8a93d3157e4
---

本站于 2026年11月28日上线（[b10c857](https://github.com/adramelech/MyXterm/commit/b10c857)）。它遵循与应用相同的规则：不隐藏任何东西，也不声称仓库里没有的内容。

## 网站是如何构建的

网站是纯 HTML 和 CSS，由 Cloudflare Pages 提供服务，另有几个我们自己写的小脚本：一个根据 GitHub Releases API 填充下载按钮，一个在查看器中打开截图，一个加载 Google Analytics。没有网络字体，也没有框架。Google Tag Manager 和 Google Analytics 会在每个页面上通过 Cookie 统计访问，除非你在[隐私页面](/privacy#analytics)选择退出，或者你的浏览器发送了全局隐私控制（Global Privacy Control）信号；广告功能是关闭的。向其他站点发出的唯一另一类请求，是“下载”和“发布”页面从 `api.github.com` 获取发布列表。响应头设置了严格的内容安全策略（`default-src 'none'`；脚本、样式和图片来自本站，另加 Google 的标签和分析脚本，不允许内联脚本）。隐私页面里写的正是这些。

几条规则让这一切保持诚实（[680e9db](https://github.com/adramelech/MyXterm/commit/680e9db)）：

- 各处都用同一句话描述发布状态。11 月 28 日那句是“目前还没有已签名的发布版本”；自 12 月 3 日起，它会点明首个候选版本，并说明哪些构建已签名。预览构建被标注为测试构建，绝不会当作正式发布版本的下载。
- 功能表来自 `docs/features.toml`，变更日志来自 `CHANGELOG.md`。
- 页面带有注明日期的“最后更新”一行。
- 开发日志根据 git 历史生成，并链接到每一个提交。

## 网站上的无障碍

11 月 28 日的重新设计（[64b9ce2](https://github.com/adramelech/MyXterm/commit/64b9ce2)）让截图变得清晰可读。完整窗口按 1:1 显示，细节裁剪图按原始尺寸显示，每张图片都在一个可用键盘操作的查看器中打开。没有 JavaScript 时，它仍然是指向 PNG 的普通链接。正文字号为 17 px，每行约 68 个字符。页面有跳转链接，浅色主题与深色主题一致，移动端菜单是原生的展开收起元素，在 375 px 宽度下不会出现横向滚动。页脚链接的点击目标为 24 px，无法使用的内容是纯文本，而不是假按钮。

## 应用中的无障碍

- **键盘优先。**自 11 月 27 日起，Tab 和 Shift+Tab 可在按钮、标签页、主机卡片和菜单行之间移动，并带有可见的焦点环，Enter 或 Space 可触发当前聚焦的控件（[32aad5e](https://github.com/adramelech/MyXterm/commit/32aad5e)）。文本框仅在通过键盘获得焦点时才显示焦点环，所以点击不会留下多余的焦点环。
- **对比度有测试。**每个主题都由一项测试检查：文本为 4.5:1，“高对比度”主题为 7:1，控件边框为 3:1（[0e22e30](https://github.com/adramelech/MyXterm/commit/0e22e30)）。自 11 月 28 日起，该测试还覆盖了悬停和选中的行（[e29c7ae](https://github.com/adramelech/MyXterm/commit/e29c7ae)）。
- **字号下限。**10 px 的文字已不再使用：标签和键帽至少为 11 px（Windows 上为 12 px），提示和说明文字为 12 px（[ea245c4](https://github.com/adramelech/MyXterm/commit/ea245c4)）。
- **用文字，而不只是颜色。**PROD、Telnet 的“未加密”、LOG FAILED 和“连接到 PROD”都以文字明确写出，因此不依赖于分辨红色和绿色。

## 尚未完成

截至 2026年11月28日，终端输出的屏幕阅读器支持处于**计划中**状态（[features.toml](https://github.com/adramelech/MyXterm/blob/main/docs/features.toml) 中的 TERM-013），还没有用 VoiceOver、NVDA 或 Orca 测试过。减少动态效果的处理以及精心挑选的强调色也尚未完成。如果你依赖辅助技术，把哪里对你不可用报告给我们，是你能做出的最有价值的贡献之一。
