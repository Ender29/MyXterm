---
title: 在干净的 Windows Server 上首次运行，以及由此发现的两个 Bug
slug: first-run-on-clean-windows
publish: 2027-03-22
summary: 首个在全新 Windows Server 2022 上运行的 MyXterm 构建无法启动。CI 为什么没能发现，如何修复，以及此后在 Windows 上验证了哪些内容。
source: bfd76180a56d
---

每次 CI 运行都会为 Windows 构建 MyXterm。但能构建，并不等于能在一台没有为开发配置过的机器上运行。2026年11月28日，我们把一个未签名的 CI 预览版复制到实验室里一台干净的 Windows Server 2022 虚拟机上，立刻发现了两个 Bug。

## Bug 1：“找不到 VCRUNTIME140.dll”

应用根本无法启动。可执行文件以单独 DLL 的方式链接了 Microsoft 的 C 运行时，而干净的 Windows Server 上没有安装这个可再发行组件。

CI 为什么没有发现？CI 在 Windows 上已经运行了启动检查，即 `myxterm --version`。但 GitHub 的 Windows 运行器预装了 Visual C++ 可再发行组件，所以这项检查在一台本来就不可能暴露问题的机器上通过了。

## Bug 2：控制台窗口

第二个 Bug 只是外观问题，但很烦人。应用旁边会打开一个黑色的控制台窗口，因为可执行文件被构建成了控制台程序。

## 修复

两个问题在当天都已修复，见 [ae3070e](https://github.com/adramelech/MyXterm/commit/ae3070e)：

- 在 Windows 上现在以静态方式链接 C 运行时，设置位于 `.cargo/config.toml`。CI 和发布任务会显式传入同一个标志，因为在任务中设置 `RUSTFLAGS` 会替换配置文件中的标志。
- 发布风格的构建使用 Windows GUI 子系统，因此不会打开控制台。
- 桌面 CI 任务现在会在 **`myxterm.exe` 仍然导入 `VCRUNTIME140.dll` 时失败**。这项检查不依赖运行器碰巧安装了什么。

有问题的那个预览版仍在 GitHub Releases 上，并被标注为在干净的 Windows 上有问题。修复后的版本是 [preview-ae3070e](https://github.com/adramelech/MyXterm/releases/tag/preview-ae3070e)，其中明确写着这是未签名的测试构建，不是正式发布。

## 之后验证了什么

修复后的预览版在同一台虚拟机上运行过（结果记录在 [f8e6b01](https://github.com/adramelech/MyXterm/commit/f8e6b01)）。Windows SmartScreen 提示发布者未知，这对未签名的构建来说是预期之中的。MyXterm 启动后进入“主机”首次运行页面。本地 PowerShell 标签页通过 ConPTY 正常工作，有提示符，输入也正常。

在那台机器上验证过的就只有这些。截至 2026年11月28日，Windows 构建上的 SSH 和 RDP、MSI 安装程序，以及一台干净的 Linux 机器，都**没有**手动验证过。它们在 [features.toml](https://github.com/adramelech/MyXterm/blob/main/docs/features.toml) 的 APP-102 下被列为未完成。

## 已有的 Windows 约定

一些 Windows 方面的工作更早，在 11 月 27 日就已合入（[c850b28](https://github.com/adramelech/MyXterm/commit/c850b28)）。应用快捷键使用 Ctrl+Shift，这样单独的 Ctrl+字母仍然留给 Shell；Alt+1 到 9 切换标签页；Shift+Insert 和 Ctrl+Insert 分别用于粘贴和复制。本地 Shell 是 PowerShell，系统自带的 OpenSSH 取自 System32。有一个测试会解析每一个快捷键，因为曾经有一个错误的绑定导致应用在启动时崩溃。“本地 Shell”选择器还会列出 PowerShell 7 和 5、cmd、Git Bash、MSYS2、Cygwin 以及 WSL 发行版（[5c7f4b9](https://github.com/adramelech/MyXterm/commit/5c7f4b9)）。在 Windows 上，新建的 SSH 会话默认使用内置引擎，因为随附的 OpenSSH 无法在多个窗格之间共享同一个连接。

教训很简单：CI 的启动检查只能证明二进制文件能在 CI 运行器上运行，仅此而已。真正的检验是一台干净的机器。
