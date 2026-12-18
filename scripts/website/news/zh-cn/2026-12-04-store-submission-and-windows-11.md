---
title: MyXterm 提交至 Microsoft Store，RC5 在 Windows 11 上接受测试
slug: store-submission-and-windows-11
publish: 2026-12-04
kind: announcement
summary: MyXterm 0.1.0-rc.5 已提交至 Microsoft Store，正在等待审核。我们还在 Windows 11 上手动测试了 RC5：哪些功能正常，哪些问题正在修复。
source: debced16e6dc
---

2026年12月4日，我们将 [MyXterm 0.1.0-rc.5](/news/release-candidate-5) 提交到了 Microsoft Store。Microsoft 的审核（认证）通常需要一到三个工作日；上架后我们会再发文通知。在此之前，Windows 用户可以使用[下载页面](/download)上的 `.msi` 或便携版 `.zip`。

## 为什么要上架商店版

- **没有 SmartScreen 警告。** 我们的 Windows 文件暂未代码签名，所以 Windows 会对 `.msi` 发出警告；而商店包在分发时由 Microsoft 签名。
- **由 Windows 负责更新。** Windows 像对待其他商店应用一样安装和更新它；MyXterm 自带的更新检查在这里是关闭的。和每个 MyXterm 版本一样，它免费，也不需要账户。
- **同一个应用。** 由同一套 CI 从与 GitHub 发行版相同的 commit 构建。

商店页面上的截图来自真实的 Windows 版本，其中的主机是虚构的，地址是文档专用地址：

![Windows 上的“主机”页面](/assets/news/store-windows/hosts.png)
![并排的两个 PowerShell 窗格](/assets/news/store-windows/split.png)
![命令面板](/assets/news/store-windows/palette.png)
![浅色主题](/assets/news/store-windows/light.png)

## 在 Windows 11 上手动测试 RC5

RC5 在我们新的测试机（Windows 11 企业版 24H2）上经过了两轮手动测试。

### 正常的功能

- **安装。** 在 Edge 中下载的 `.msi` 与 `SHA256SUMS` 一致。Edge 和 SmartScreen 提示该文件“不常被下载”，并提示发布者未知，这对未签名的文件来说符合预期；智能应用控制没有拦截它。“关于”页面显示 0.1.0-rc.5。
- **本地 Shell。** 标签页中的 PowerShell 和 cmd、颜色、在回滚缓冲区中搜索、Ctrl+Shift+C / Ctrl+Shift+V。开启后，右键粘贴可以正常使用（“设置 > 终端 > 用鼠标粘贴”；默认关闭）。
- **标签页和窗格。** 重命名、复制、重新排序、拆分、“关闭其他标签页”、Ctrl+Shift+T，以及用 Ctrl+Shift+P 打开的命令面板。
- **SSH、SFTP 和隧道。** 密钥登录、首次连接时的主机密钥检查（之后不再提示）、下载、带“文件已存在”选项的上传、本地端口转发和 SOCKS 代理。
- **远程桌面中的剪贴板。** 西里尔字母文本在 Mac 和 Windows 之间双向完整传递。
- **主题。** 深色、浅色和高对比度；最大化、还原，以及 Windows 11 的贴靠布局（Win+Z）。
- **导出。** 终端输出可保存为文本和 HTML。
- **内存。** 没有标签页时，MyXterm 自身约占用 15 MB，打开 30 个 PowerShell 标签页时为 149 MB，空闲时 CPU 占用为 0%；退出对话框统计出了全部 30 个会话。
- **卸载。** “设置 > 应用”会移除程序，并保留你已保存的会话。

内置的远程桌面客户端也首次通过网络级别身份验证（NLA）登录了 Windows 11。

### 我们发现的问题，将在 RC6 中修复

- **远程桌面登录卡片：** Tab 键无法在用户名和密码字段之间切换；当服务器需要 NLA 而你没有输入密码时，这些字段会消失；已保存的凭据可能被命名为“RDP RDP …”。已修复（[#138](https://github.com/adramelech/MyXterm/pull/138)）。
- **SSH：** 如果会话的密钥文件不存在，MyXterm 会悄悄改为询问密码，而不是说明文件缺失。
- **“文件”面板：** 重命名文件时，Ctrl+A 不会选中旧名称，所以新名称会接在旧名称后面。
- **标题栏：** 在 Windows 上，它跟随 Windows 的浅色或深色模式，而不是 MyXterm 的主题。

### 尚未测试

- 在 Windows 上从应用内更新，以及使用空配置文件的首次启动：正在进行中。
- 125% 和 150% 的显示缩放：通过远程桌面无法更改缩放比例。
- 基础之外的讲述人功能，以及 60 个标签页（测试机只有 4 GB 内存）。
- X11 转发，以及在 Windows 内部通过远程桌面连接另一台计算机。

发现了问题？请在 [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions) 告诉我们。
