---
title: 绝不降级的 FTP 和 FTPS 客户端
slug: ftp-and-ftps
publish: 2027-02-22
summary: MyXterm 自己的 FTP/FTPS 引擎：除非你要求使用明文 FTP，否则必须使用 TLS；文件名无法注入命令；校验级别如实标注。
source: c8ddc840591a
---

FTP 虽然古老，但仍有大量设备、托管面板和文件投递点在使用它。2026年11月28日，MyXterm 有了自己的 FTP 和 FTPS 客户端，基于 tokio 和 rustls 编写，而不是使用现成的 FTP 库。原因记录在 [ADR-0007](https://github.com/adramelech/MyXterm/blob/main/docs/architecture/adr/ADR-0007-ftp-own-client.md) 中。

先说状态。**截至 2026年11月28日，这是一个引擎，而不是你可以点击使用的功能。** 它位于与 SFTP 相同的传输引擎之后，但应用中还没有 FTP 会话。

## 协议核心

核心在 [d51e6f4](https://github.com/adramelech/MyXterm/commit/d51e6f4) 中落地，带有 33 个单元测试，以及 16 个针对进程内模拟 FTP/FTPS 服务器的测试。

- **显式 FTPS，没有降级的退路。** AUTH TLS，然后是 PBSZ 0 和 PROT P，都是必需的。如果服务器拒绝 TLS，连接会在发送密码之前关闭。明文 FTP 只作为明确的“未加密”模式存在。
- **由操作系统检查证书。** 自签名证书会连同其主体、名称、有效期和 SHA-256 一起显示，因此你可以只针对这一台主机和端口信任它。证书变更时会直接中止连接。数据连接复用控制连接的 TLS 会话，并且必须出示相同的证书。
- **不会通过名称注入。** 带换行符的文件名会被拒绝，而不会变成第二条命令，LIST 也从不接受路径参数。
- **不信任服务器给出的地址。** 优先使用 EPSV。在 PASV 响应中，其中的地址会被忽略，改用你实际连接的那台服务器。
- 密码绝不会出现在错误信息或日志中，非 UTF-8 的文件名会逐字节保留。

## 如实的校验

FTP 后端（[0f61028](https://github.com/adramelech/MyXterm/commit/0f61028)）使用与 SFTP 相同的临时文件、冲突询问和文件夹复制。FTP 能保证的比 SFTP 少，引擎如实说明，而不是假装一样：

- 上传是“按名称检查”的，因为 FTP 没有可供核对的已打开文件句柄；
- 只有在提供 `HASH SHA-256` 或 `XSHA256` 的服务器上，才会标为“SHA-256 已校验”，绝不使用 MD5 或 CRC；否则标为“大小已校验”；
- 在完全无法重命名文件的服务器上，上传会在写入任何内容之前停下，并在原地写入文件之前先询问你。它绝不会自行这样做。

## 公共服务器

同一天，一个只读探测程序对公共镜像站执行了匿名登录、列目录、SIZE、MDTM 和一次小文件下载（[925704f](https://github.com/adramelech/MyXterm/commit/925704f)；结果见 [FTP_INTEROP_2026-11-28.md](https://github.com/adramelech/MyXterm/blob/f9b76f6e4d3b69458f12ea57a6480626d7d6d765/docs/testing/FTP_INTEROP_2026-11-28.md)）。显式 FTPS 在一台服务器上端到端运行成功，两条连接都使用 TLS 1.3。明文 FTP 在四台服务器上运行成功，MLSD 和旧式 LIST 两种列表格式都有。不支持 TLS 的服务器在发送密码之前就被放弃了。有一台服务器对每个客户端都返回握手失败；现在的错误信息会说明服务器终止了握手，并且没有发送任何密码。

那次运行中的一个后续事项变成了一次修复（[3d75aac](https://github.com/adramelech/MyXterm/commit/3d75aac)）。第一个地址失效的情况，例如会悄悄丢包的 IPv6，过去要白白耗费完整的 15 秒超时。现在连接尝试按 RFC 8305 的方式每隔 250 毫秒启动一个，先连上的获胜。

## 尚未完成

仍待完成：应用中的 FTP 会话、在真实服务器上测试上传（公共镜像站是只读的，所以计划使用测试容器），以及在 Windows 和 Linux 上的检查。状态：[features.toml](https://github.com/adramelech/MyXterm/blob/main/docs/features.toml) 中的 PROTO-006。
