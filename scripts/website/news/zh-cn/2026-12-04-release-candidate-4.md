---
title: MyXterm 0.1.0-rc.4：开几十个标签页不再报“Too many open files”，“全部打开”每次只登录四台主机
slug: release-candidate-4
publish: 2026-12-04
kind: announcement
summary: RC4 提高了打开文件数的上限，几十个标签页不会再因“Too many open files”失败，“全部打开”也真正做到每次只登录四台主机。
source: 9892a38e69b1
---

[MyXterm v0.1.0-rc.4](https://github.com/adramelech/MyXterm/releases/tag/v0.1.0-rc.4) 已于 2026年12月4日发布在 GitHub 上。它修复了 [RC3](/news/release-candidate-3) 的两个已知问题，两者都是在 macOS 上手动测试 RC3 时发现的，其余内容没有改动。它仍是预发布版本，目前还没有稳定版。

## 下载与校验

在[发布页面](https://github.com/adramelech/MyXterm/releases/tag/v0.1.0-rc.4)可以找到：适用于 Apple 芯片 Mac 的 `.dmg` 和 `.zip`，适用于 Windows x64 的 `.msi` 和便携版 `.zip`，适用于 Linux x64 的 `.deb`、`.rpm`、AppImage 和 `.tar.gz`。Mac 版应用已签名并经 Apple 公证；Windows 和 Linux 的文件暂未代码签名，所以 Windows SmartScreen 会弹出警告。请对照 `SHA256SUMS` 校验每个文件（[方法](/articles/is-myxterm-safe-to-install)）。

## 已修复

### 开几十个标签页不再出现“Too many open files”

打开 47 个标签页（通过“全部打开”建立的 30 个 SSH 会话，加上 17 个本地 Shell）后，再开一个本地 Shell 就会失败，报“Too many open files (os error 24)”，重试也一样。从 Finder 或 Dock 启动的 Mac 应用，打开文件数的软限制只有 256，而 MyXterm 从未调高它，每个终端标签页却要占用几个文件描述符。现在 MyXterm 在启动时自行调高软限制，调到硬限制，但最高不超过 10,240，适用于 macOS 和 Linux。它不会调低限制，也不会因此无法启动。Windows 没有这样的限制（[#129](https://github.com/adramelech/MyXterm/pull/129)）。

### “全部打开”每次只登录四台主机

对一个含 12 台主机的文件夹执行“全部打开”，界面显示 4 台正在连接、8 台在等待，但服务器在任何密码输入之前就已经看到全部 12 个连接。密码一再失败时，也没有任何东西会让它停下来。每次只连四台，在真实网络中很重要：OpenSSH 对未认证连接超过 `MaxStartups` 设置后会开始拒绝，而在许多主机上尝试同一个错误密码，可能把账户锁定。现在，一个标签页会一直占着名额，直到它的登录流程结束：登录成功、失败、尝试次数用尽、断开或被关闭。仍然打开着的密码提示也会占着名额。某次登录失败会暂停其余的连接，并显示“继续”和“取消其余”，即使你之前关掉了那个提示栏也一样。PROD 会话从不进入队列（[#130](https://github.com/adramelech/MyXterm/pull/130)）。

## 已改进

- 每个终端标签页少用一个文件描述符：在 macOS 上从 5 个降到 4 个，由测试实测得出（[#129](https://github.com/adramelech/MyXterm/pull/129)）。
- 如果仍然碰到上限，提示信息会点明这个上限和已打开的终端数量，并建议关闭一些标签页。
- 暂停中的“全部打开”在没有任何进行中的连接时会停止它的定时器，因此空闲窗口不做任何工作（[#130](https://github.com/adramelech/MyXterm/pull/130)）。

## 新增

- `MYXTERM_DEBUG_FDS=1` 会打印调高前后的打开文件数上限，方便提交问题报告。

## 尚未测试

- 两项修复都有回归测试：一个把上限降到 256，然后打开 70 个本地终端会话；另一个在模拟实验室中统计被接受的连接数，在旧代码上结果是 12 而不是 4，测试会失败。
- 尚未手动重复的有：从 Finder 启动已签名的应用并打开 47 个或更多真实标签页，以及用错误密码对真实 SSH 服务器执行“全部打开”。
- Windows 和 Linux：这些修复目前只经过 CI 验证。

要管理大量主机？请看我们的指南：[管理大量 SSH 会话](/docs/guides/manage-many-ssh-sessions)，也欢迎在 [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions) 告诉我们你的发现。
