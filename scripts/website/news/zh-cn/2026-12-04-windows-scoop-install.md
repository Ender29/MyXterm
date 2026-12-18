---
title: 在 Windows 上用 Scoop 安装 MyXterm
slug: windows-scoop-install
publish: 2026-12-04
kind: announcement
summary: MyXterm 有了自己的 Scoop bucket：两条命令即可在 Windows 上安装候选版本，下载会经过校验，你的数据在更新后依然保留。
source: e53cd93dee50
---

自 2026年12月4日起，MyXterm 有了自己的 [Scoop](https://scoop.sh/) bucket，名为 [adramelech/scoop-bucket](https://github.com/adramelech/scoop-bucket)。如果你已经在 Windows 上用 Scoop，那么只要在 PowerShell 里运行两条命令，就能装上当前的候选版本：

```
scoop bucket add myxterm https://github.com/adramelech/scoop-bucket
scoop install myxterm/myxterm-rc
```

## 新增

- **软件包 `myxterm-rc`。** 它就是 [GitHub Releases](https://github.com/adramelech/MyXterm/releases) 上的便携版 `.zip`。Scoop 负责解压，并附带“开始”菜单快捷方式。安装时，不需要管理员权限。需要注意，候选版本暂未代码签名。
- **经过校验的下载。** Scoop 会把文件与随发行版发布的 SHA-256 比对，如果两者不一致，就拒绝安装。
- **更新后依然保留的数据。** 设置、会话、日志和受信任的 SSH 主机，都存放在 Scoop 的 persist 文件夹 `~\scoop\persist\myxterm-rc\data` 中，所以更新后、重新安装后，它们都还在。若要连它们一起删除，请运行 `scoop uninstall --purge myxterm-rc`。已保存的密码，一如既往地存放在 Windows 凭据管理器中。
- **新版本自动跟进。** bucket 每四小时检查一次 GitHub Releases，发现新的候选版本时，无需任何人手动操作，就会自动跟进。
- **MyXterm 知道自己来自 Scoop。** 从下一个候选版本开始，以这种方式安装的副本，在更新检查发现新版本时，不会再自行替换自己的文件。更新页面会改为显示命令：`scoop update myxterm-rc`。这样做，是为了让 Scoop 记录的版本保持准确。在此之前，如果你用的是 0.1.0-rc.5，请用这条命令更新，不要在应用内更新。

详细信息，请见 [Windows 下载页面](/download-windows)，以及 [MyXterm 把你的数据存放在哪里](https://github.com/adramelech/MyXterm/blob/main/docs/user/DATA_LOCATIONS.md)。

## 已修复

本文没有修复内容。

## 尚未测试

- 安装流程已在 GitHub Actions 的 `windows-latest` 运行器上通过，详见 bucket 自己的[检查](https://github.com/adramelech/scoop-bucket/actions)。不过，目前还没有人在 Windows 10 或 11 的桌面上，手动试过一遍。
- MyXterm 如何识别 Scoop 安装，目前由针对文件夹布局的自动化测试覆盖，但还没有在真实的 Scoop 安装中，运行过一次。

如果你试用了，请在 [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions) 告诉我们结果如何。
