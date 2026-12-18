---
title: 凭据只存放在系统钥匙串中，别无他处
slug: credentials-and-keychain
publish: 2027-01-25
summary: 具名凭据只保存在钥匙串、凭据管理器或 Secret Service 中，对何时发送已保存的密码有严格规则，并支持密码管理器 CLI。
source: ee3c5684a803
---

一个会保存密码的终端，必须回答两个问题：密码存放在哪里，以及什么情况下才允许它离开。MyXterm 的答案在 2026年11月27日 落地。

## 存放位置：系统机密存储，没有回退方案

密码库 crate（[033d0b0](https://github.com/adramelech/MyXterm/commit/033d0b0)）把机密保存在 macOS 钥匙串（作为不同步的条目）、Windows 凭据管理器或 Linux 的 Secret Service 中。任何操作系统上都没有文件回退。如果 Linux 桌面上没有运行任何 secret service，MyXterm 会提示存储不可用，并且什么都不保存，而不是去写一个文件。在内存中，机密在释放时会被清零，在调试输出中会被隐去。这项决策记录在 [ADR-0003](https://github.com/adramelech/MyXterm/blob/main/docs/architecture/adr/ADR-0003-vault-keychain.md) 中。

一条凭据包含名称、登录名和**主机范围**，即它可以用于哪些主机。范围保存在钥匙串记录本身里；普通的设置文件只保留名称索引。“凭据”标签页可以添加、修改和删除凭据，并统计每条凭据被多少个会话使用。机密只在带掩码的输入框中键入，用完立即清除，之后不会再次显示（[7285d3c](https://github.com/adramelech/MyXterm/commit/7285d3c)）。在会话编辑器中，“登录方式”可以选择 SSH 密钥和代理，或某条具名凭据。

## 发送时机：登录时的已保存密码

在使用内置 SSH 引擎的标签页上，只有以下条件全部满足时，才会替你发送已保存的密码（[c767083](https://github.com/adramelech/MyXterm/commit/c767083)）：

- 这是目标主机自己的密码提示，绝不是跳板机的，也绝不是 keyboard-interactive 的提问；
- 主机、端口和用户与凭据的范围相符；
- 主机密钥已经是已知的，因此首次连接到新密钥时，永远不会发送已保存的密码；
- 在这条连接上还没有发送过。

如果服务器拒绝了它，这条凭据会被标记为已拒绝，且不会再次发送。你会看到正常的密码卡片，并附有一条说明，告知该凭据已保存的密码被拒绝。标记为“使用前确认”（Confirm before use）的凭据，会先在窗格内询问。

## 密码管理器

一条凭据也可以指向 1Password（`op://` 引用）、Bitwarden（条目 ID，并且已有 `bw unlock` 会话）或 KeePassXC（一个 `.kdbx` 文件和条目）。MyXterm 从不询问密码管理器的主密码。KeePassXC 的数据库密码只会通过标准输入交给 `keepassxc-cli`（[b6ad532](https://github.com/adramelech/MyXterm/commit/b6ad532)）。

厂商的 CLI 被视为可能在你不知情时被替换的东西（[b823ba1](https://github.com/adramelech/MyXterm/commit/b823ba1)）。它的文件和所在文件夹必须属于你或 root，并且不能被其他人写入。它的身份会被固定，并只向你展示一次以供确认，之后任何变化都会阻止下一次运行。它以最小化的环境运行，在 UI 线程之外执行，并带有超时。机密只在需要时获取，从不缓存，失败时也绝不回退到另一份机密。“测试”按钮只会说“正常，已收到机密”。

## 实际状态

截至 2026年11月28日：密码管理器凭据在登录时尚未被使用，应用也如实说明了这一点。它们还没有用真实的 CLI 试过，而且在 Windows 上处于关闭状态。Windows 和 Linux 的机密存储已在 CI 中编译，但尚未在真实桌面上检查过。参见 [features.toml](https://github.com/adramelech/MyXterm/blob/main/docs/features.toml) 中的 VAULT-001、VAULT-101 和 VAULT-102。
