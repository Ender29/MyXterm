---
title: 会自行清理的 SSH 隧道
slug: ssh-tunnels
publish: 2027-02-01
summary: 已保存的本地、远程和 SOCKS 转发，带实时状态，默认只绑定回环地址，不预选承载主机，崩溃后也不会遗留孤立的 ssh 进程。
source: aee7f01e4189
---

隧道这类功能，大家设置一次就忘了，直到某个端口突然被占用，或者上周的某个 `ssh -N` 还在运行。MyXterm 的隧道管理器在 2026年11月27日 落地，先是引擎（[387de43](https://github.com/adramelech/MyXterm/commit/387de43)），随后是一个标签页（[d2030d9](https://github.com/adramelech/MyXterm/commit/d2030d9)）。

## 可以设置什么

从命令栏或命令面板打开“隧道”标签页。隧道是通过一台 SSH 服务器保存下来的本地（`-L`）、远程（`-R`）或动态 SOCKS（`-D`）转发。你可以通过搜索已保存的会话来选择服务器，搜索结果会显示每个会话的环境，也可以直接键入 `user@host`。没有任何预选项，所以隧道不会悄悄借道一台生产主机（[737b696](https://github.com/adramelech/MyXterm/commit/737b696)）。隧道可以放进分组。

每条隧道都会显示实时状态：已连通、正在重连，或失败并附带原因。Web 目标带有“在浏览器中打开”（Open in browser）按钮。关闭标签页后隧道会继续运行，因为运行器并不属于这个标签页。

## 保护你的默认设置

- **默认只绑定回环地址。** 把监听器绑定到局域网需要明确同意，并且会被报告为风险。
- **冲突在启动前就被发现。** 重复的监听地址会被标出，被占用的本地端口会立即失败，并给出直白的提示，例如“port 8080 on 127.0.0.1 is already in use”。
- **自动启动绝不使用 PROD 承载主机。**
- **文件中没有机密。** `tunnels.toml` 不含任何密码，并以原子方式写入，同时保留一份备份。

## 运行方式

引擎运行你系统自带的 `ssh -N`，使用结构化参数（绝不是 shell 字符串），并带有 `ExitOnForwardFailure`、`BatchMode` 和保活。如果连接断开，它会以有上限的退避间隔重连，最长 60 秒。停止一条隧道时，会连同整个进程组一起停止 ssh。每条隧道还有一个私有的控制套接字，所以即使 MyXterm 本身崩溃，遗留的 ssh 进程仍然可以通过它被找到并关闭。

这个标签页已在 11月27日 用一台实验室虚拟机检查过：转发成功建立，通过它读到了远端的 SSH 横幅，点击“停止”后没有遗留任何 ssh 进程。

## 来自真实服务器的修复

针对真实服务器的一次实验室测试暴露出三个粗糙之处，已在 11月28日 修复（[f567c48](https://github.com/adramelech/MyXterm/commit/f567c48)）。现在把 `user@host` 键入为承载主机时，不需要多点一次就能生效。隧道类型标签不再溢出表单。针对不受信任的主机密钥的报错，现在会说明该怎么处理。

## 限制

截至 2026年11月28日，隧道只能用密钥或代理登录。需要密码的隧道暂不支持。在 Windows 上，运行器可以在没有控制套接字的情况下工作，但这条路径尚未在真实机器上验证过。RDP 和 VNC 会话已经可以把这个引擎用于它们的“通过 SSH”选项，后续的文章会介绍。设计记录在 [ADR-0005](https://github.com/adramelech/MyXterm/blob/main/docs/architecture/adr/ADR-0005-tunnels-openssh-runner.md) 中，状态见 [features.toml](https://github.com/adramelech/MyXterm/blob/main/docs/features.toml) 中的 TUN-001。
