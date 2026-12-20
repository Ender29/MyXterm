---
title: 把你的会话从 MobaXterm、PuTTY 和 SecureCRT 搬过来
slug: importing-sessions
publish: 2027-03-01
summary: 支持 MobaXterm、PuTTY、SecureCRT 和 ~/.ssh/config 的会话导入器：它们会读取什么，绝不会读取什么，以及哪些内容尚未覆盖。
source: 6a28b11e1131
---

如果换终端意味着要把两百台主机重新输入一遍，没有人会愿意换。MyXterm 从最初几天起就有导入器。本文说明它们会读取什么，同样重要的是，它们不会读取什么。

## ~/.ssh/config

自 2026年11月27日起，侧边栏会把 `~/.ssh/config` 中的主机放在单独的分组里显示（[9555bb6](https://github.com/adramelech/MyXterm/commit/9555bb6)）。这是只读视图：MyXterm 绝不会写入该文件。

## MobaXterm

菜单中的“导入 MobaXterm 会话”，或“主机”页面上的“导入”，可以读取 `.mxtsessions` 导出文件或 `MobaXterm.ini` 文件。解析器于 11 月 27 日合入（[6001002](https://github.com/adramelech/MyXterm/commit/6001002)），导入操作也在同一天合入（[a18d5de](https://github.com/adramelech/MyXterm/commit/a18d5de)）。

- 它会导入 SSH 会话，包括其文件夹和 SSH 网关。它能理解 MobaXterm 的转义方式，也能处理旧版 Windows 代码页的文本。
- 它**绝不会读取密码**，即使文件中包含密码。
- 其他类型的会话会被跳过并计数，横幅会告诉你导入了多少个会话、跳过了哪些内容。
- 重复导入是安全的。会话拥有稳定的 ID，所以第二次导入不会产生重复项。

## PuTTY 和 SecureCRT

这两个导入器都在 11 月 27 日合入（[413e398](https://github.com/adramelech/MyXterm/commit/413e398)），当天晚上就有了对应的菜单项（“导入 PuTTY 会话”和“导入 SecureCRT 会话”，另外“主机”页面上还有来源选择器，见 [c850b28](https://github.com/adramelech/MyXterm/commit/c850b28)）。

- **PuTTY：**支持 `.reg` 导出文件（UTF-16 或 UTF-8，包括旧的 REGEDIT4 文件）以及 Linux 上的 `~/.putty/sessions` 文件夹。它会读取主机、端口、用户、密钥文件、压缩、X11、代理转发、保活和远程命令。PuTTY 的“文件夹/名称”约定会变成文件夹。代理设置以及 `.ppk` 或 Windows 密钥路径会被报告出来，让你知道哪些地方需要手动修正。
- **SecureCRT：**支持 XML 导出文件和 `Config/Sessions/*.ini` 目录树。已保存的密码会被计数并报告，但绝不会被解码或存储。XML 读取器会拒绝 DOCTYPE 声明，也不会展开实体，所以恶意构造的导出文件无法使用常见的 XML 攻击手法。

每个解析器都对文件大小、行长度、字段长度和会话数量设有上限。测试中包含被截断的输入和乱码输入，仅 PuTTY 和 SecureCRT 的解析器就新增了 23 个测试。

## 凭据由你自己保管

没有任何导入器会搬运机密。导入之后，你把需要的密码添加为命名凭据，它们只保存在你的系统钥匙串中。之前的一篇文章介绍了它们的工作方式。

## 尚未完成

截至 2026年11月28日：

- PuTTY 和 SecureCRT 导入器尚未用这两款程序的真实导出文件验证过。
- 直接从 Windows 注册表读取 PuTTY 会话，以及导入前的试运行预览，目前都还没有。
- 这些工具中的非 SSH 会话（RDP、VNC、Telnet、串口）都不会被导入。
- **Royal TS 是计划中，尚未开始。**我们写了一份对比文档，研究了导入需要做什么。计划是导入连接和凭据的名称，绝不导入密码（[ROYAL_TSX_GAP_2026-11-28.md](https://github.com/adramelech/MyXterm/blob/main/docs/research/ROYAL_TSX_GAP_2026-11-28.md)）。

状态：[features.toml](https://github.com/adramelech/MyXterm/blob/main/docs/features.toml) 中的 SESS-005、SESS-006 和 SESS-008。
