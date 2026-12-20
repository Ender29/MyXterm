---
title: MyXterm for Mac 现已签名并经 Apple 公证；Microsoft Store 随 RC1 上线
slug: mac-signed-and-notarized
publish: 2026-12-03
kind: announcement
summary: Mac 构建现已使用 Developer ID 签名并经 Apple 公证，macOS 打开时不再出现警告。Microsoft Store 和 Homebrew 随 RC1 推出。
source: 52271690d222
---

直到今天，MyXterm 的每个 Mac 下载包都是未签名的，macOS 也会提示这一点：“身份不明的开发者”，甚至“已损坏”。现在情况改变了。以下内容均为2026年12月3日的状态。

## 新增内容

### macOS 上的签名与公证

主分支的 Mac 构建现在使用项目的 Apple Developer ID **Developer ID Application: Pavel Stegnii** 签名，并经 Apple 公证（[#98](https://github.com/adramelech/MyXterm/pull/98)）。我们在构建日志中检查了首个这样的构建 0bbbf8d：`spctl` 对应用和 .dmg 都报告 `source=Notarized Developer ID`，公证票据也都已附加（stapled）。已附加意味着 Mac 无需先联系 Apple，就能验证这张票据。

对你来说，这意味着双击就能打开 MyXterm。初次打开时，macOS 会询问一次是否打开从互联网下载的应用，所有 App Store 之外的应用都是如此。不需要再去“隐私与安全性”（Privacy & Security）里点“仍要打开”（Open Anyway），也不需要 `xattr` 命令。我们的文章[安装 MyXterm 安全吗？](/articles/is-myxterm-safe-to-install)介绍了如何在“终端”中自行检查签名。

新的 **Trail** 图标也已进入应用：Dock 和 Finder 现在都会显示它（[#96](https://github.com/adramelech/MyXterm/pull/96)、[#108](https://github.com/adramelech/MyXterm/pull/108)）。“关于”窗口里显示的仍是旧图标，修复正在审查中。

### Homebrew，随 RC1 推出

Homebrew tap 已经准备好。v0.1.0-rc.1 发布后，用下面这条命令即可安装候选版本：

```
brew install --cask adramelech/tap/myxterm@rc
```

目前还不能使用：tap 要等 RC1 才会有首个 cask。

### Microsoft Store，随 RC1 推出

开发者账号和 Store 中的应用名称都已设置好。从发布流水线向 Store 提交每个版本的任务正在审查中。首个版本会与 RC1 一起提交给微软。微软的审核通常需要一到三个工作日。通过审核后，Store 页面将是 apps.microsoft.com/detail/9P17PJMVCL8P。该页面尚未上线，MyXterm 目前也不在 Store 中。

Store 的意义在于：微软会为它分发的内容签名，因此通过 Store 安装不会出现 SmartScreen 警告。GitHub 上的 .msi 和 .zip 文件目前仍未签名，所以 Windows 可能会对它们发出警告。

## 已修复

- macOS 上的“已损坏”和“身份不明的开发者”提示，适用于 0bbbf8d 及之后的构建。
- 最新 macOS 上空白的 Dock 图标（[#88](https://github.com/adramelech/MyXterm/discussions/88)）。

## 尚未测试

- 签名只是在构建日志中检查过，还没有在一台全新的 Mac 上下载预览版并实际打开验证。
- Mac 构建目前仅支持 Apple 芯片，还没有 Intel 版本。
- Homebrew 命令和 Store 页面只有在 RC1 发布后才能测试。

每个下载包仍附带 `SHA256SUMS` 文件，MyXterm 也依然免费，无需账号，没有遥测。有疑问，或者仍然看到警告？请在 [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions) 告诉我们。
