---
title: 针对公共服务器测试 Telnet、SSH 和网络工具
slug: public-interop-telnet-ssh-tools
publish: 2027-02-15
summary: 2026年11月28日，以只读方式测试了六个 Telnet 服务、四种 SSH 实现和网络工具，发现并修复了两个真实的 bug。
source: 41bbdb8031f6
---

只针对自己的代码做测试，证明的只是你的代码与它自己意见一致。2026年11月28日，MyXterm 的 Telnet 客户端、内置 SSH 引擎和网络工具，对照一些专供匿名使用的公共服务运行了测试。完整的记录见 [PUBLIC_INTEROP_2026-11-28.md](https://github.com/adramelech/MyXterm/blob/f9b76f6e4d3b69458f12ea57a6480626d7d6d765/docs/testing/PUBLIC_INTEROP_2026-11-28.md)。

## 规则

每次运行都很轻量，并且是只读的：每台服务器每种模式只建立一次连接，不用账户，不用密码（连公开的演示密码也不用），不打开任何 SSH 通道，也不扫描任何地址范围。RDP 和 VNC 被有意排除在外，因为它们没有合规的公共测试服务器。

## Telnet：六台服务器，一个 bug

一个探测程序让真实的客户端通过一个抓包点运行，该抓包点会记录双向的每一个字节。随后它检查 MyXterm 显示的文本，是否与对服务器所发内容进行独立解码的结果逐字节一致。这些服务器是 telehack.com、freechess.org、nethack.alt.org、towel.blinkenlights.nl、aardmud.org 和一个业余爱好者的 BBS。它们合起来提供了认证、加密、MUD 压缩、GMCP 和行模式，客户端对这些选项都予以拒绝。每台服务器上的显示流都与参照结果一致，没有出现协商循环。

**这个 bug：** 该 BBS 在正式接受 MyXterm 提出的“发送终端类型”的提议之前，就先询问了终端类型。客户端只有在该选项被确认之后才作答，所以服务器始终不知道自己面对的是 `xterm-256color`。既然提议是 MyXterm 自己提出的，这样的请求就应视为接受，BSD telnet 也是这样处理的。已在 [559f224](https://github.com/adramelech/MyXterm/commit/559f224) 中修复，并附带一个在旧代码上会失败的回归测试。

## SSH：四种实现，一个 bug

内置引擎连接了 github.com、gitlab.com、test.rebex.net 和一台 ssh-chat 服务器，只提供一把新生成的、不在任何地方登记过的一次性密钥。它使用临时的 known_hosts 文件，从不读取 `~/.ssh`。测试涵盖了首次使用、已固定的密钥、已哈希的固定密钥，以及一个故意写错的固定值。主机密钥指纹与 GitHub 和 GitLab 公布的一致，在这两家上，错误的固定值都在认证开始之前就被以“主机密钥已变更”为由拒绝了。在接受任何公钥的 ssh-chat 上，这把一次性密钥成功登录，随后引擎立即断开，没有打开任何通道。

**这个 bug：** 在 ssh-chat 登录时，引擎在 `chacha20-poly1305` 旁边报告了一个 HMAC。这个 HMAC 虽然经过协商，却从未被使用，因为 AEAD 密码自带完整性校验，`ssh -v` 对它们打印的是 `<implicit>`。在安全信息展示中显示一个并不起保护作用的算法，会造成误导。已在 [035a9d1](https://github.com/adramelech/MyXterm/commit/035a9d1) 中修复，并附带测试。

## 网络工具

针对 github.com 和 scanme.nmap.org（Nmap 项目专为此目的提供的主机）的端口检查，都正确地显示了开放、关闭和被过滤的端口。这次运行还覆盖了 DNS 成功与失败、有应答与完全丢包的 ping，以及带有无响应跳数和多路由器跳数的 traceroute。没有发现 bug。

## 这些测试没有覆盖什么

所有测试都来自同一台 Mac，使用 IPv4。Telnet 没有在真实的网络设备上测试过，SSH 的密码登录、shell、SFTP 和端口转发也没有通过互联网测试过。这份记录还列出了后续事项，例如在登录失败时显示协商出的算法，以及对不支持严格密钥交换的服务器发出警告。
