---
title: MyXterm 目前走到了哪一步，以及如何参与
slug: roadmap-and-contributing
publish: 2027-04-12
summary: 首个系列的最后一篇：功能追踪表显示了什么，通往 1.0 的路线图是什么样，以及目前最有帮助的贡献方式。
source: fd4c57dcd3d4
---

这是第二十篇每周文章。这个系列从“主机”页面开始，依次讲到 SSH、文件、隧道、控制台、日志和发布。每篇文章描述的都是写作当时（2026年11月28日）已有的内容，并附上相应的提交。这一篇则退后一步，看看全貌。

## 如实计数

MyXterm 把每一个计划中的功能都记录在一个机器可读的文件里，即 [docs/features.toml](https://github.com/adramelech/MyXterm/blob/main/docs/features.toml)，本站的功能表也由它驱动。2026年11月28日，它列出了 200 个功能：

- 53 个部分完成：可以使用，但并非所有验收项都已满足或经过验证；
- 1 个进行中；
- 146 个计划中；
- **目前还没有任何一个被标记为已实现或已验证。**

最后一行是有意为之的。在该文件中，`implemented`（已实现）表示功能满足其验收标准，而 `verified`（已验证）还要求在适用的每个平台上测试都通过（[ENGINEERING_RULES.md](https://github.com/adramelech/MyXterm/blob/main/docs/ENGINEERING_RULES.md)）。这些文章里展示的大部分内容都是真实可用的，但按这个标准衡量仍然只是部分完成。除上述计数之外，我们不公布任何进度百分比。

## 通往 1.0 的路线

[路线图](https://github.com/adramelech/MyXterm/blob/main/ROADMAP.md)用一句话给出了 1.0 的范围。它包括快速的 GPU 终端和本地 Shell，带跳板机、代理和 MFA 的 SSH，主机身份安全，以及带校验传输的 SFTP。然后是隧道、串口控制台、10,000 个会话并支持从 MobaXterm、PuTTY 和 OpenSSH 导入、工作区、日志、高亮、命令面板，以及带签名的更新检查，覆盖 macOS、Windows 和 Linux。之后是 Telnet 和 mosh，再之后是应用内嵌的 RDP、VNC、X11 和 FTP/FTPS，更往后是网络工具箱，以及策略文件和自动化 CLI 等企业功能。路线图不承诺任何日期，每一层功能都是免费的。

前面几篇文章指出的那些缺口，例如嵌套拆分、输出着色的规则文件、密码管理器登录、应用内的 FTP 会话、Windows Shell 的日志记录以及代码签名，都归入这些里程碑。

## 如何参与

MyXterm 采用 Apache-2.0 许可证并永久免费：没有付费版，没有账号，没有遥测。[贡献指南](https://github.com/adramelech/MyXterm/blob/main/CONTRIBUTING.md)说明了现阶段最有帮助的事情：

1. **错误报告和真实工作流。**你实际上如何在 50 个标签页和几千台主机之间工作，比一个功能愿望更有价值。请使用 [GitHub Issues](https://github.com/adramelech/MyXterm/issues) 或 [Discussions](https://github.com/adramelech/MyXterm/discussions)。
2. **在 Windows 和 Linux 上测试。**这些文章里大多数“未验证”的说明都与这两个系统有关。在干净的机器上运行一次预览构建并写成报告，就能填补真正的空白。
3. **阅读 `docs/` 中的设计文档**，并指出其中的错误。
4. **代码**，按 [Developer Certificate of Origin](https://developercertificate.org/) 签署，以符合约定式提交的 pull request 提交，并且在三个系统上 CI 全部通过。

每一份贡献都要遵守两条规则。绝不要包含真实的主机名、地址、凭据或客户的输出：使用虚构数据，就像这些文章里的每一张截图那样。也不要声称有你没有实际运行过的测试、平台或基准测试结果。如果想自己构建 MyXterm，请参阅[构建指南](https://github.com/adramelech/MyXterm/blob/main/docs/BUILD_GUIDE.md)。安全问题请通过[安全政策](https://github.com/adramelech/MyXterm/blob/main/SECURITY.md)提交，而不要发公开的 issue。

感谢阅读。新闻会继续在 [Atom 订阅源](/news.xml)中更新，完整的开发日志在[新闻页面](/news)。
