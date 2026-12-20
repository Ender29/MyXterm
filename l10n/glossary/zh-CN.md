# Simplified Chinese (zh-CN) glossary

Status: machine draft, researched against public Simplified Chinese (Mainland China) UIs and documentation. Not reviewed by a native speaker (see `zh-CN-open-questions.md`). Part 1 is the app glossary (`l10n/app/zh-CN.toml`), part 2 is the website and documentation vocabulary (`website/i18n/glossary.zh-CN.md` is the translator-facing file derived from it).

## Conventions

- **Register:** 你, not 您. The Microsoft Simplified Chinese style guide asks for 你; the Apple support pages opened and the Microsoft Learn pages use 你; some Windows Terminal resource strings and Rust's site still say 您 (older text), so the style guide decides. Instructions use short imperatives ("请选择…", "点击…"); labels, buttons and menu items have no subject. Safety texts keep exactly the meaning of the English; only 您 was changed to 你.
- **Punctuation:** full-width `，。：；？！（）` inside Chinese sentences. The repo check (`xtask/src/l10n_style.rs`) rejects ASCII `, . : ; ? ! ( )` after a Han character. Note: the Microsoft style guide's software convention is half-width `: ? ! ()` with a space; the full-width form follows the Chinese Copywriting Guidelines (CCG) and Windows zh-CN UI text, and the repo check enforces it. Complete English sentences, product names and code stay half-width (CCG: "遇到完整的英文整句、特殊名词，其内容使用半角标点").
- **Quotes:** curly “ ” for quoted names and UI labels, ‘ ’ inside them. 「」『』 are not used (the repo check bans them; Microsoft style uses curly quotes in Simplified Chinese).
- **Ellipsis:** one character "…" with no space ("连接…"). "正在…" for ongoing actions ("正在连接…"), as the Microsoft style guide asks.
- **Dash:** no em dash. Use "，" "：" or a new sentence. Ranges keep the en dash from the source ("1–3600 秒").
- **Spacing:** one space between Han characters and Latin letters or digits ("共 {n} 项", "SSH 密钥", "PROD 主机"); none between a number and 月 or between full-width punctuation and neighbours (CCG). The 12 remaining "no space" warnings of `l10n check` are the short month names ("1月" … "12月"), which are written without a space on purpose (see open questions).
- **Key names stay English** as printed on the key in the app (`Ctrl`, `Shift`, `Alt`, `Enter`, `Esc`, `Tab`, `Delete`, `Insert`, `PgUp`, `PgDn`, `F2`…). No 键 or 组合键 after them (Microsoft style guide).
- **Computer:** 计算机 (Microsoft style guide: 计算机 for "computer", 电脑 only for "PC"). "this computer" is 此计算机 or 这台计算机. The one place that says 电脑 is the machine-name plate for "this PC" (这台电脑).
- **App / application:** 应用 for app (system app, 应用设置), 应用程序 only in running text where a full word reads better.
- **Names:** "…名" instead of "…名称" where it is the label of a field ("主机名", "用户名", "文件名"), as the Microsoft style guide asks.
- **Select:** 选择 for "select/choose"; 所选 for "selected".
- **Buttons:** one translation per core verb (checked by `cargo xtask l10n check`): 保存, 取消, 删除, 关闭, 连接, 断开连接, 覆盖, 跳过, 重命名, 复制, 粘贴, 确定, 打开. "Retry" is 重试 and "Try again" is 再试一次 (two buttons of one file may not read the same). "Dismiss" is 关闭.
- **Never translated:** MyXterm, SSH, SFTP, SCP, RDP, VNC, Telnet, mosh, SOCKS, X11, ZMODEM, ProxyJump, NLA (only spelled out once in the long form), TLS, PuTTY, MobaXterm, SecureCRT, FreeRDP, OpenSSH, XQuartz, known_hosts, authorized_keys, Shell (the program, kept in Latin as in the Windows Terminal, GNOME and KDE zh-CN UIs), BREAK, OSC 133, Wake-on-LAN, Ping, Traceroute, Commander (the file-manager view name), keyboard-interactive, PROD / STG / LAB plates, file paths and file names, `{placeholders}`, `\n`.

## Sources

Only pages and files that were actually opened and read (text only, nothing executed):

- **MS-Style** = Microsoft Simplified Chinese Style Guide, PDF `zho-chn-StyleGuide.pdf` (download.microsoft.com/download/1/5/9/159cb91c-b61b-4385-97ca-80ccc7ff1fa0/zho-chn-StyleGuide.pdf, reached via aka.ms/chinese-simplified-styleguide).
- **WT** = Windows Terminal, `Resources/zh-CN/Resources.resw` and the `en-US` counterpart of TerminalSettingsEditor, TerminalApp, TerminalControl, TerminalConnection and CascadiaPackage (raw.githubusercontent.com/microsoft/terminal/main/src/cascadia/…). WindowsTerminal and Remoting returned 404 (not read).
- **VSC** = VS Code Simplified Chinese language pack, `main.i18n.json` (raw.githubusercontent.com/microsoft/vscode-loc/main/i18n/vscode-language-pack-zh-hans/translations/main.i18n.json), Chinese side only.
- **Konsole** = invent.kde.org/utilities/konsole/-/raw/master/po/zh_CN/konsole.po
- **GNOME-T** = gitlab.gnome.org/GNOME/gnome-terminal/-/raw/master/po/zh_CN.po
- **Remmina** = gitlab.com/Remmina/Remmina/-/raw/master/po/zh_CN.po
- **FileZilla** = sources.debian.org/data/main/f/filezilla/3.72.1-1/locales/zh_CN.po
- **MS-Learn** = learn.microsoft.com/zh-cn pages: OpenSSH overview, OpenSSH key management, OpenSSH server configuration, RDP files, remote desktop clients, remote-desktop-mac, the AVD clipboard redirection page, remote-desktop-allow-access; and for the website part the Windows Terminal overview, install, troubleshooting and FAQ pages.
- **Apple** = support.apple.com/zh-cn/guide/keychain-access/kyca1083/mac, support.apple.com/zh-cn/guide/terminal/welcome/mac, support.apple.com/zh-cn/guide/mac-help/mh40616/mac. Other Apple Terminal and security pages returned HTTP 429 (not read).
- **Bitwarden** = github.com/bitwarden/clients, `apps/browser/src/_locales/zh_CN/messages.json`.
- **CCG** = Chinese Copywriting Guidelines (raw.githubusercontent.com/sparanoid/chinese-copywriting-guidelines/master/README.zh-Hans.md), for spacing and punctuation.
- **Rust** = www.rust-lang.org/zh-CN/ (home, tools/install, community, governance). **K8s** = kubernetes.io/zh-cn/ (home, releases, releases/notes, tools, contribute).

Not read, on purpose or by failure: WinSCP (its Chinese file is only distributed as a zip; the coordinator ruled out archive downloads), Apple Terminal pages other than the welcome page (HTTP 429), Apple security and notarization pages (HTTP 429), 1Password (no source found). Docker (`docs.docker.com/zh/`, `docker.com/zh-cn/`: 404) and the VS Code website (English only) have no Simplified Chinese site pages that could be opened, so they are not cited.

## Part 1: App terms

Counts in the first column are occurrences of the English term in `l10n/app/source.toml` (only given for terms with 5 or more).

| English | Chosen | Rejected | Sources | Note |
|---|---|---|---|---|
| session (323) | 会话 | 对话, 连接 | WT, Konsole, Remmina, FileZilla "会话" | Compounds: 会话树, 会话编辑器, SSH 会话, PROD 会话, 远程会话. |
| tab (260) | 标签页 | 选项卡, 标签 | Konsole, GNOME-T, FileZilla, Apple Terminal "标签页"; WT and VS Code editor use 选项卡 | Chosen because the network-tool and macOS UIs agree and "标签" alone means "label". Open question. |
| label (69) | 标签 | 标记 | Konsole "描述标签" | Environment labels, session labels. Not 标签页. |
| pane (52) | 窗格 | 面板, 分屏 | WT "关闭窗格" | The Files "panel" is 面板 (see below). |
| split | 拆分 | 分割, 分屏 | WT "拆分选项卡", Konsole "拆分视图" | Split right = 向右拆分. |
| panel (Files panel, 11) | 面板 | 窗格 | VSC | 文件面板. 窗格 = pane inside a tab; 面板 = docked panel. |
| sidebar (7) | 侧边栏 | 侧栏 | VSC "侧边栏" | Draft had 侧栏. |
| workspace (27) | 工作区 | 工作空间 | WT "工作区" | |
| profile | 配置文件 | 配置方案 | WT, GNOME-T, FileZilla; Konsole "配置方案" | |
| folder (139) | 文件夹 | 目录 | WT, FileZilla | "directory" (a technical path on a server) is 目录. |
| host (276) | 主机 | 主机名 (that is hostname) | Konsole, FileZilla "主机", Remmina "主机名" for hostname | A host entry in the session tree is 主机; the typed address is 主机名 or 地址. |
| hostname | 主机名 | 主机名称 | Remmina, MS-Style ("xxx名") | |
| remote (121) | 远程 | 远端 | Remmina, WT | Adjective and noun ("远程桌面", "远程主机", "到达远程"). |
| local (39) | 本地 | 本机 | FileZilla, WT | |
| computer / this computer | 计算机 / 此计算机 | 电脑 | MS-Style | The draft mixed 电脑 and 计算机; unified to 计算机. 电脑 is the MS term for "PC" only: the plate "this PC" is 这台电脑. |
| device | 设备 | 装置 | MS-Learn | Network device, console device. |
| server | 服务器 | 伺服器 | all | |
| jump host (20) | 跳板机 | 跳转主机, 跳转服务器 | VSC ProxyJump strings | Chain = 跳板链. |
| bastion | 堡垒机 | 堡垒主机 | no opened source uses it; common operations term | Only in examples ("经堡垒机访问"). Open question. |
| gateway | 网关 | | Remmina | RD Gateway = 远程桌面网关 (Remmina). |
| identity | 身份 | 标识 | | Identity strip = 身份栏; in "host+identity" = 主机与身份. |
| environment (17) | 环境 | | | PROD/STG/LAB environment labels: 环境标签. "production" = 生产, "production host" = 生产主机. |
| production (18) | 生产 | 正式, 线上 | | "PROD-like" = 类生产环境. |
| password (168) | 密码 | 口令, 密码字 | Remmina, FileZilla, Bitwarden | |
| passphrase (21) | 密码短语 | 口令, 通行短语 | VSC "SSH 密钥密码", Bitwarden "密码短语", MS-Learn "密码短语" (also "通行短语") | Draft had 口令. |
| user name | 用户名 | 用户名称 | Konsole, Remmina, FileZilla | |
| login (name) | 登录名 | 登陆 | | 登录, never 登陆. |
| sign in (verb) | 登录 | 登陆, 签到 | MS-Style | "Signing in…" = 正在登录…. |
| credential (52) | 凭据 | 凭证, 证书 | Remmina, VSC, FileZilla "凭据" | Saved credential = 已保存的凭据. |
| secret (18) | 机密 | 密文, 秘密 | Remmina "机密"; FileZilla "秘密访问密钥" | 密文 means ciphertext: wrong. Secret reference = 机密引用. |
| vault (4) | 密码库 | 保管库, 保险库, 保险箱 | Bitwarden "密码库" | The encrypted vault file. Open question (1Password). |
| keychain (8) | 钥匙串 | | Apple Keychain Access "钥匙串访问" | System keychain = 系统钥匙串. |
| keyring | 密钥环 | | Remmina | Linux Secret Service text only. |
| credential manager | 凭据管理器 | | MS-Learn | Windows Credential Manager. |
| private key (2) | 私钥 | | Remmina "SSH 私钥文件", Konsole | Never shown or copied. |
| public key (6) | 公钥 | | Remmina, FileZilla | |
| key pair | 密钥对 | | MS-Learn | |
| host key (15) | 主机密钥 | 主机键, 服务器密钥 | FileZilla "主机密钥不匹配", Remmina, VSC | A changed host key stops the connection ("主机密钥已更改"). |
| fingerprint (13) | 指纹 | 指印, 指纹码 | FileZilla, Remmina "自动接受指纹" | |
| known_hosts | known_hosts | 已知主机 | VSC keeps the file name | File name, never translated. "Known hosts" as a heading: 已知主机. |
| trust (16) | 信任 | 相信 | FileZilla "总是信任该证书" | "Trusted:" = 受信任：. |
| certificate (43) | 证书 | 凭证 | FileZilla | TLS certificate = TLS 证书. |
| agent (SSH agent, 30) | SSH 代理 | 代理 (alone) | MS-Learn (ssh-agent) | Written "SSH 代理" everywhere so it is not confused with the plain proxy (代理). |
| proxy (43) | 代理 | 代理服务器 | Remmina "代理" | Short form for UI; 代理服务器 only where a full word is needed. |
| sign-in broker (auth broker) | 登录代理 | | | Internal concept ("one auth broker per connection"). Open question. |
| algorithm (5) | 算法 | | Remmina | |
| key exchange | 密钥交换 | | Remmina "KEX（密钥交换）算法" | |
| cipher | 加密算法 | 密码 | Remmina "对称加密" | FileZilla's "TLS 密码" is ambiguous. |
| compression | 压缩 | | FileZilla | |
| authentication | 身份验证 | 认证 | WT, FileZilla "身份验证失败" | MS-Style prefers 身份验证. |
| NLA | 网络级别身份验证 (NLA) | 网络层身份验证 | MS-Learn | Full form once in help text, NLA in short plates. |
| tunnel (48) | 隧道 | 通道 | VSC (135), Remmina 隧道 7 vs 通道 14 | SSH tunnel = SSH 隧道. |
| port (67) | 端口 | 接口 | Konsole, FileZilla | Serial port = 串口 (below). |
| port forwarding (forward, 23) | 端口转发 | 转发端口 | Remmina "端口转发" | X11 forwarding = X11 转发. |
| listen (5) | 监听 | 侦听 | FileZilla, Konsole, Remmina "监听"; VSC and MS-Learn "侦听" | Open question. Listen port = 监听端口; bind address = 绑定地址. |
| bind address | 绑定地址 | 绑定的地址 | | |
| loopback | 环回 | 回环 | not checked in an opened source | Only in explanations; unverified. |
| terminal (91) | 终端 | 终端机 | WT, GNOME-T, Remmina | |
| shell (53) | Shell | 外壳, 命令行 | WT "shell", GNOME-T "Shell" / "登录 shell", Konsole "Shell 错误" (Konsole also "外壳" once), Remmina "安全 Shell", Apple Terminal guide "shell 脚本" | Kept in Latin, capital S in labels. "login shell" = 登录 Shell. |
| command (61) | 命令 | 指令 | WT, Konsole | Command bar = 命令栏; command history = 命令历史记录. |
| command history | 命令历史记录 | 命令历史 | WT "历史记录大小", VSC "历史记录" | Draft had 命令历史. |
| command palette | 命令面板 | | VSC "命令面板" | |
| quick connect | 快速连接 | 快捷连接 | FileZilla "快速连接栏" | |
| prompt (15) | 提示符 | 提示 | GNOME-T keyword list 提示符; WT and Konsole use 提示 | Shell prompt only. A "prompt" asking the user is 提示. |
| snippet | 片段 | 代码段, 快速命令 | WT "片段" | Konsole "快速命令" rejected: our snippets can hold text, not only commands. |
| macro | 宏 | | VSC | |
| scrollback | 回滚 | 滚动缓冲, 历史行 | WT "可滚动回看的行数", Apple "限制回滚行数" | Scrollback buffer = 回滚缓冲区. Open question. |
| selection (10) | 所选内容 | 选区, 选择 | WT, VSC | "Copy selection" = 复制所选内容. |
| clipboard (46) | 剪贴板 | | Konsole, WT, Remmina | |
| paste (49) | 粘贴 | | all | Paste guard = 粘贴保护. |
| copy | 复制 | 拷贝 | all but Apple (拷贝) | Apple Terminal says 拷贝; the Microsoft, KDE and GNOME UIs say 复制. Open question. |
| duplicate (session) | 复制会话 | 创建副本 | WT "复制标签页" | Same verb as Copy; see open questions. |
| bell | 响铃 | 提示音, 铃声 | GNOME-T "终端响铃"; WT "铃声通知样式" | |
| cursor | 光标 | | WT | |
| font (16) | 字体 | | WT | Font size = 字号 (WT). |
| monospace | 等宽 | | WT, GNOME-T | |
| ligatures | 连字 | | WT, Konsole | |
| theme | 主题 | | FileZilla, VSC | Colour scheme = 配色方案 (WT, Remmina). |
| light / dark | 浅色 / 深色 | 亮色 / 暗色 | WT | |
| high contrast | 高对比度 | | VSC, MS-Learn | |
| appearance | 外观 | | | |
| zoom in / out | 放大 / 缩小 | | | UI scale = 界面缩放. |
| fullscreen | 全屏 | | WT, GNOME-T | |
| window | 窗口 | | | |
| menu | 菜单 | | | |
| keyboard | 键盘 | | | Key names stay English. |
| mouse | 鼠标 | | | |
| shortcut | 快捷键 | 热键 | GNOME-T | |
| dialog | 对话框 | | | |
| settings (48) | 设置 | 设定 | WT, Apple "系统设置" | Path style: “设置 > RDP/VNC 客户端” (quoted). |
| preferences (13) | 首选项 | 偏好设置 | GNOME-T, Remmina, VSC "首选项" | Draft had 偏好设置. |
| general | 常规 | | | |
| advanced | 高级 | | | "Advanced SSH" = 高级 SSH. |
| optional | 可选 | | | In parentheses "（可选）". |
| editor (22) | 编辑器 | | | Text editor = 文本编辑器. |
| import (16) / export (6) | 导入 / 导出 | | Remmina, FileZilla | |
| log (52) | 日志 | 记录 | FileZilla "日志文件", Remmina "审计日志" | "Start logging" = 开始记录日志. |
| history (6) | 历史记录 | 历史 | WT | |
| search (9) / find | 搜索 / 查找 | | Konsole | Find in scrollback = 在回滚缓冲区中查找. |
| filter (11) | 筛选 | 过滤 | MS-Style 筛选; Konsole, FileZilla 过滤 | Filter commands = 筛选命令. |
| favorites | 收藏 | 书签 | | Bookmarks (Konsole, FileZilla) are a different concept. |
| tag | 标记 | 标签 | | "tagged non-PROD" = 标记为非 PROD. Mark (commander bar) = 标记. |
| template (16) | 模板 | | Remmina | |
| update (39) | 更新 | | | Security update = 安全更新. |
| release (16) | 版本 | 发行版 | K8s "发行版本" | In the app: 版本. |
| preview build (8) | 预览版 | 测试版 | MS-Learn | |
| stable | 稳定版 | | MS-Learn "稳定的公共版本" | |
| portable (10) | 便携版 | 绿色版 | WT "便携模式" | Portable data folder = 便携数据文件夹. |
| installer | 安装程序 | 安装器 | MS-Learn; Rust uses 安装器 | |
| install | 安装 | | Remmina | |
| restart | 重启 | | WT "重启会话" | |
| quit / exit | 退出 | | | "Close MyXterm?" is 关闭 MyXterm？ when the source says Close. |
| connect | 连接 | | FileZilla, Remmina | |
| disconnect (15) | 断开连接 | 断开 | FileZilla | Past tense: 已断开连接. In running text "断开" is accepted. |
| reconnect (35) | 重新连接 | 重连 | FileZilla "重新连接"; Remmina "重连" | Buttons are short; text uses 重新连接. |
| connection | 连接 | | | |
| connect timeout | 连接超时 | | Remmina | Timeout = 超时. |
| keep-alive | 保活 | 保持连接 | draft; FileZilla "保持连接" | Label "keep-alive · 5 min" is 保活 · 5 分钟. Open question. |
| idle | 空闲 | | | |
| retry | 重试 | | | See button rule for "Try again". |
| cancel | 取消 | | | |
| save | 保存 | | | |
| close | 关闭 | | WT | |
| open | 打开 | | | |
| delete (40) | 删除 | | all | Danger confirm: "删除 {label}？" |
| remove (20) | 移除 | 删除 | WT | Remove from a list; not the same as delete. |
| rename (11) | 重命名 | | all | |
| skip (7) | 跳过 | | | |
| overwrite (6) | 覆盖 | | Remmina, FileZilla | |
| resume (4) | 继续 | 恢复, 续传 | WT 继续; Remmina 恢复; FileZilla 续传 | "Resume recording" = 继续录制. |
| undo (6) | 撤销 | | | |
| reset (4) | 重置 | | Konsole | |
| clear (9) | 清除 | 清空 | | Clear scrollback = 清除回滚缓冲区. |
| refresh | 刷新 | | | |
| lock (8) / unlock (7) | 锁定 / 解锁 | | | |
| dismiss (5) | 关闭 | 忽略 | | Banner Dismiss = 关闭. |
| apply | 应用 | | | |
| OK | 确定 | 好 | MS-Style | |
| show / hide | 显示 / 隐藏 | | | |
| next / previous | 下一个 / 上一个 | | | |
| follow | 跟随 | | | Follow system = 跟随系统. |
| pin | 固定 | | | |
| transfer (11) | 传输 | | FileZilla | Verified transfer = 已校验的传输. |
| upload (16) / download (19) | 上传 / 下载 | | all | |
| send / receive | 发送 / 接收 | | | ZMODEM Receive (confirm) = 接收（确认）. |
| verify / verified | 校验 / 已验证 | | FileZilla "校验值" for checksum | Transfer verification (SHA-256) = 校验; identity "verified" = 已验证. |
| checksum | 校验和 | 校验值 | Remmina "校验和" | |
| permissions (6) | 权限 | | FileZilla | Octal mode = 八进制权限. |
| owner (10) | 所有者 | 属主 | | |
| symbolic link | 符号链接 | 软链接 | | |
| hidden files | 隐藏文件 | | | |
| conflict | 冲突 | | | Conflict card = 冲突卡片. |
| queue | 队列 | | FileZilla | |
| file manager | 文件管理器 | | | |
| browse | 浏览 | | | |
| serial (23) | 串口 | 序列号, 串行 | Remmina "串口"; FileZilla "序列号" is the serial number | Serial console = 串口控制台. |
| console (10) | 控制台 | | | |
| baud rate | 波特率 | | | The field "Speed (baud)" is 速率（波特）. |
| data bits / parity / stop bits / flow control | 数据位 / 奇偶校验 / 停止位 / 流控制 | 流控 | Konsole "流控制" | |
| BREAK | BREAK | | | Serial BREAK signal, never translated. |
| Wake-on-LAN | Wake-on-LAN | 网络唤醒 | | "magic packet" = 魔术包. Open question. |
| magic packet | 魔术包 | | | |
| traceroute / ping | Traceroute / Ping | | | |
| DNS lookup | DNS 查询 | | | |
| multi-input (11) | 同步输入 | 多路输入, 多输入 | | Typing into several panes; open question. |
| broadcast | 广播 | | | The Run-on-N "Broadcast". |
| canary | 金丝雀 | | | Run-on-N stage. Open question. |
| stage | 阶段 | | | |
| read-only | 只读 | | | |
| remote desktop | 远程桌面 | | MS-Learn | |
| device redirection | 设备重定向 | | MS-Learn | Drive redirection = 驱动器重定向. |
| drive | 驱动器 | 磁盘 | MS-Learn | Drive letter = 盘符. |
| clipboard redirection | 剪贴板重定向 | | MS-Learn | |
| resolution | 分辨率 | | | |
| colour depth | 颜色深度 | | | |
| RDP client | RDP 客户端 | | | |
| screen sharing | 屏幕共享 | | Apple | VNC macOS Screen Sharing = 屏幕共享. |
| gateway (RD Gateway) | 远程桌面网关 | | Remmina | |
| terminal bell | 终端响铃 | | GNOME-T | |
| strip / identity strip | 身份栏 | 标识条 | | Non-hideable bar naming host and identity. |
| plate | 标识 | 标牌 | | The PROD/STG/LAB badge in running text. Keep PROD, STG, LAB in Latin. |
| card (host key card, conflict card) | 卡片 | | | |
| toolbar | 工具栏 | | | |
| status bar | 状态栏 | | | |
| tooltip | 提示 | 工具提示 | | |
| hint | 提示 | | | |
| warning | 警告 | | | |
| error | 错误 | | | |
| failed | 失败 | | | "Couldn't …" = 无法…; "{e}" is appended after "：". |
| not found | 未找到 | | | |
| unsupported | 不支持 | | | |
| experimental | 实验性 | | | |
| offline | 离线 | | | |
| account | 账户 | 账号, 帐户 | MS-Style 帐户/账户; Remmina "账户" | 账户 chosen (the standard written form). "No account" = 无需账户. |
| license / licence | 许可证 | 授权 | K8s, Rust | |
| privacy | 隐私 | | MS-Learn | |
| telemetry | 遥测 | | VSC "遥测" | |
| exit code | 退出代码 | 退出码 | MS-Learn | |
| item (n items) | 项 | 个 | | "{n} 项" for generic items, "{n} 个会话", "{n} 个文件" for countable nouns; the number comes before the measure word. |

## Part 2: Website and documentation vocabulary

Sources, in order: Microsoft Learn zh-cn (Windows Terminal pages), Apple zh-cn, then how well-known open-source Chinese sites word the same things (Rust, Kubernetes). Docker and VS Code have no Chinese site pages that can be opened (see Sources). These rows decide the wording of `website/i18n/glossary.zh-CN.md`.

| English | Chosen | Rejected | Sources | Note |
|---|---|---|---|---|
| open source | 开源 | 开放源代码 | Rust ("开源"), K8s ("开源系统") | "free and open source" = 免费开源 (not 自由开源). |
| free forever | 永久免费 | 终身免费, 永远免费 | | Matches the claim "free forever: no license key, no paid edition". Phrase carries no tilt toward trial or freemium. |
| free (no cost) | 免费 | 自由 | | 自由 means freedom (libre); never use it for price. |
| Apache-2.0 licence | Apache-2.0 许可证 | 阿帕奇, 授权 | Rust and K8s pages opened use 许可 and 授权 in footers ("CC BY 4.0 授权"); no opened page names a software licence in full | 许可证 chosen (it names the document), the licence name stays in Latin. Open question. |
| release notes | 发行说明 | 发布说明, 版本说明 | K8s "发行版本说明" | Kubernetes 发行版本说明; short form 发行说明. |
| changelog | 变更日志 | 更新日志, 更新记录 | K8s "变更日志" | Release notes page = 发行说明 (变更日志). |
| known limitations | 已知限制 | 已知问题 | MS-Learn "已知问题" | MS "known issues" = 已知问题; "known limitations" is a different page: 已知限制. |
| known issues | 已知问题 | | MS-Learn | |
| download | 下载 | | Rust, K8s, MS-Learn | Download page = 下载页面. |
| installer | 安装程序 | 安装器, 安装包 | MS-Learn; Rust "安装器" | The .msi/.exe. |
| installation package | 安装包 | | | The file; use for .deb/.rpm/.dmg when "package" means the file. |
| portable (build) | 便携版 | 绿色版 | WT "便携模式" | Windows .zip / Linux .tar.gz. |
| package manager | 包管理器 | | Rust "包管理器" | Scoop, Homebrew, WinGet are 包管理器. |
| roadmap | 路线图 | 路线规划 | Rust "2018 年路线图" | |
| comparison | 对比 | 比较 | Rust, K8s | Feature comparison = 功能对比. |
| alternative | 替代品 | 替代方案, 替换 | | "A MobaXterm alternative" = MobaXterm 的替代品; no source opened. Open question. |
| telemetry | 遥测 | | VSC | "No telemetry" = 无遥测. |
| signed and notarized | 已签名并经 Apple 公证 | 已签名并公证 | Apple pages did not contain 公证 on the pages opened | The wording 公证 could not be verified from an opened Apple page (HTTP 429 on the relevant ones). Open question. |
| code-signed | 已代码签名 | | | |
| unsigned | 未签名 | | | |
| Gatekeeper | Gatekeeper | | Apple | Kept (macOS feature name). |
| SmartScreen | SmartScreen | | | |
| how-to | 指南 | 如何 | MS-Learn | Guide title: "如何…" only as a question title. |
| troubleshooting | 故障排除 | 疑难解答 | MS-Learn Windows Terminal troubleshooting page "故障排除" | |
| FAQ | 常见问题 | 常见问题解答 | MS-Learn "常见问题解答"; K8s | Short form 常见问题 for headings. |
| getting started / quick start | 快速入门 | 开始使用 | Rust "入门" | |
| requirements | 系统要求 | | | |
| build from source | 从源代码构建 | 从源码编译 | K8s, Rust | 构建 (build). |
| source code | 源代码 | 源码 | | |
| contributing | 参与贡献 | 贡献指南 | K8s "贡献", Rust | |
| DCO sign-off | DCO 签署 | | | |
| report an issue | 报告问题 | 登记问题 | Rust "报告问题"; K8s "登记一个问题" | |
| discussion (GitHub) | 讨论 | | | GitHub Discussions stays in Latin. |
| stable release | 稳定版 | | MS-Learn | |
| release candidate (RC) | 候选版本 (RC) | 候选发行版 | | RC1 plate stays. |
| preview build | 预览版 | | MS-Learn | PREVIEW plate stays. |
| platform | 平台 | | | |
| production safety | 生产环境安全 | | | |
| host key check | 主机密钥检查 | | | |
| imports sessions | 导入会话 | | | |
| MobaXterm alternative | MobaXterm 替代品 | | | Allowed; "free MobaXterm" is banned in every language. |
| moving from X | 从 X 迁移 | | | |
| news / development log | 新闻 / 开发日志 | | | |
| language | 语言 | | | |
| "no account, no telemetry" | 无需账户，无遥测 | | | The app's own sentence (永久免费开源。无需账户。无遥测。). |
