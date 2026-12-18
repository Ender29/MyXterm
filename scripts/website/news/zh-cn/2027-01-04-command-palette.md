---
title: 一个输入框搞定主机和命令
slug: command-palette
publish: 2027-01-04
summary: 命令面板，快捷键 Cmd+K / Ctrl+Shift+K：已打开的标签页、最近的主机、所有命令，以及输入 user@host 即可连接，并且绝不会预先选中生产环境。
image: assets/crops/palette-detail.png
image_alt: 命令面板，显示 web-eu 的搜索结果和“连接到 PROD”提示。
image_full: assets/shots1120/palette-dark.png
image_caption: 搜索“web-eu”的命令面板。虚构的演示数据。
source: dd9665aefb00
---

如果在 MyXterm 中你只想记住一个快捷键，那就记住 macOS 上的 ⌘K，或者 Windows 和 Linux 上的 Ctrl+Shift+K。它会打开一个输入框，用来查找主机和命令，也可以连接到你输入的目标。

## 它是怎么来的

命令面板于 2026年11月27日加入，当时是一个模糊匹配的列表，覆盖每条命令以及每个已保存的主机或 `~/.ssh/config` 中的主机（[3a08ab2](https://github.com/adramelech/MyXterm/commit/3a08ab2)）。从一开始，主菜单和命令面板就由同一份命令列表生成，并且有一个单元测试检查命令 ID 是否唯一，以及有没有 ⌘ 快捷键泄漏到 Windows 或 Linux 上。

11月28日，它又成为连接用的唯一输入框（[e1a3236](https://github.com/adramelech/MyXterm/commit/e1a3236)）。单独的快速连接字段被移除了，并且有一个测试检查命令面板能连接旧字段所能连接的一切：`user@host`、`ssh -p 2222 user@host`、`ssh://` URL 和 `ssh host`。对输入的目标按 ⌘Enter，会先把它保存为会话。无法解析的目标会在列表中说明原因。⌘O 和 ⌘⇧P 仍然打开同一个输入框。

## 空输入框显示什么

空查询不会把全部清单一股脑列出来（[326babf](https://github.com/adramelech/MyXterm/commit/326babf)）。它按以下顺序显示：

1. 已打开的标签页，最近使用的在前（最多五个，不含当前标签页）；
2. 最近的主机（最多五个，没有历史记录时则显示你的收藏）；
3. 六条常用命令。

已打开的主机所在行会显示“已打开”，并切换到它的标签页，而不是再打开第二个连接。

## 生产环境规则

如果首行会是一个已保存的主机，则打开输入框时不选中任何项。在 ⌘K 之后立即按 Enter，绝不会把你连接到任何地方（[b5bf93a](https://github.com/adramelech/MyXterm/commit/b5bf93a)）。排在最前的标签页、命令或输入的 `user@host` 可以被预先选中，因为它们都不会在你没留意时打开已保存的生产会话。当高亮的行是生产主机时，页脚会用红色显示 **↩ 连接到 PROD**。

在当前上下文中无法执行的命令会被隐藏，而不是执行失败。例如，在没有可重新连接内容的地方，“重新连接此标签页”会被隐藏。快捷键以键帽样式显示，页脚会统计匹配数量（“N / M”）。

顺带修复了一个缺陷：标签页在命令面板后面打开之后，命令面板可能仍留在屏幕上却没有键盘焦点。现在它会正常关闭。

## 状态

截至 2026年11月28日，[features.toml](https://github.com/adramelech/MyXterm/blob/main/docs/features.toml) 中的完整命令框（APP-004）仍标记为计划中；它的验收清单比本文所述的范围更广。本文描述的内容目前已经在应用中。
